//! Monotonic frame timing while UEFI boot services are available.
//!
//! Prefer the firmware's Timestamp protocol. If it is unavailable or reports
//! unusable properties, calibrate the x86 TSC against the firmware RTC over
//! at least two seconds. Calibration may take several seconds, and its
//! accuracy is limited by the RTC resolution and scheduling latency. The TSC
//! fallback assumes a stable TSC frequency (as provided by typical QEMU
//! configurations); frequency changes or migrating between unsynchronized CPUs
//! cannot be corrected without another independent high-resolution clock.

use core::arch::x86_64::{__cpuid, _mm_lfence, _rdtsc};
use core::time::Duration;
use uefi::boot::{self, ScopedProtocol};
use uefi::proto::misc::Timestamp;
use uefi::{Result, Status};

pub struct FrameTime {
    pub delta_seconds: f32,
    pub elapsed_seconds: f32,
}

enum Source {
    Firmware(ScopedProtocol<Timestamp>),
    Tsc,
}

impl Source {
    fn read(&self) -> u64 {
        match self {
            Self::Firmware(protocol) => protocol.get_timestamp(),
            Self::Tsc => {
                // SAFETY: TSC support was checked before selecting this source.
                // LFENCE prevents earlier work moving past the timestamp read.
                unsafe {
                    _mm_lfence();
                    _rdtsc()
                }
            }
        }
    }
}

pub struct FrameClock {
    source: Source,
    frequency: u64,
    end: u64,
    last: u64,
    elapsed_ns: u128,
    tick_remainder: u128,
}

impl FrameClock {
    pub fn new() -> Result<Self> {
        if let Ok(handle) = boot::get_handle_for_protocol::<Timestamp>()
            && let Ok(protocol) = boot::open_protocol_exclusive::<Timestamp>(handle)
            && let Ok(properties) = protocol.get_properties()
            && properties.frequency >= 1_000
            && u128::from(properties.end_value) + 1 >= u128::from(properties.frequency) * 2
        {
            let source = Source::Firmware(protocol);
            let last = source.read();
            if last <= properties.end_value {
                return Ok(Self::from_source(
                    source,
                    properties.frequency,
                    properties.end_value,
                    last,
                ));
            }
        }

        // CPUID leaf 1 reports whether the processor has a TSC.
        if __cpuid(1).edx & (1 << 4) == 0 {
            return Err(Status::UNSUPPORTED.into());
        }
        let source = Source::Tsc;
        log::warn!(
            "UEFI Timestamp unavailable or unsuitable; calibrating TSC against RTC. TSC frequency changes or unsynchronized CPUs can affect timing."
        );
        let frequency = calibrate_tsc(&source)?;
        let last = source.read();
        Ok(Self::from_source(source, frequency, u64::MAX, last))
    }

    fn from_source(source: Source, frequency: u64, end: u64, last: u64) -> Self {
        Self {
            source,
            frequency,
            end,
            last,
            elapsed_ns: 0,
            tick_remainder: 0,
        }
    }

    pub fn tick(&mut self) -> Result<FrameTime> {
        let now = self.source.read();
        let ticks = counter_delta(self.last, now, self.end).ok_or(Status::DEVICE_ERROR)?;
        self.last = now;
        // Carry the fractional nanosecond too, so frequent ticks do not lose time.
        let numerator = u128::from(ticks) * 1_000_000_000 + self.tick_remainder;
        let nanos = numerator / u128::from(self.frequency);
        self.tick_remainder = numerator % u128::from(self.frequency);
        self.elapsed_ns = self.elapsed_ns.saturating_add(nanos);
        Ok(FrameTime {
            delta_seconds: (nanos as f64 / 1_000_000_000.0) as f32,
            elapsed_seconds: (self.elapsed_ns as f64 / 1_000_000_000.0) as f32,
        })
    }

    /// Stall for the remaining frame budget measured since the last tick.
    /// The next tick measures the actual elapsed time, including any overrun.
    pub fn pace(&self, frame_duration: Duration) -> Result<()> {
        let ticks =
            counter_delta(self.last, self.source.read(), self.end).ok_or(Status::DEVICE_ERROR)?;
        let elapsed_ns = u128::from(ticks) * 1_000_000_000 / u128::from(self.frequency);
        let remaining = frame_duration.as_nanos().saturating_sub(elapsed_ns);
        if remaining != 0 {
            // UEFI Stall has microsecond resolution; round up rather than spin.
            let micros = (remaining.saturating_add(999) / 1_000).min(u128::from(u64::MAX));
            boot::stall(Duration::from_micros(micros as u64));
        }
        Ok(())
    }
}

// More than half a counter period is ambiguous: treat it as a backwards jump
// instead of inventing a huge frame. This also detects most clock anomalies.
fn counter_delta(previous: u64, current: u64, end: u64) -> Option<u64> {
    if previous > end || current > end {
        return None;
    }
    let period = u128::from(end) + 1;
    let delta = if current >= previous {
        u128::from(current - previous)
    } else {
        period - u128::from(previous) + u128::from(current)
    };
    if delta > period / 2 {
        None
    } else {
        Some(delta as u64)
    }
}

fn rtc_milliseconds() -> Result<u64> {
    let time = uefi::runtime::get_time()?;
    time.is_valid().map_err(|_| Status::DEVICE_ERROR)?;
    Ok(crate::clock::milliseconds(
        time.year(),
        time.month(),
        time.day(),
        time.hour(),
        time.minute(),
        time.second(),
        time.nanosecond(),
    ))
}

fn calibrate_tsc(source: &Source) -> Result<u64> {
    let mut previous = rtc_milliseconds()?;
    let mut start = None;
    // A finite bound also handles a stopped or unavailable RTC. Stall duration
    // is used only to limit polling, never as a measurement of elapsed time.
    for _ in 0..1500 {
        boot::stall(Duration::from_millis(10));
        let now = rtc_milliseconds()?;
        let counter = source.read();
        if now < previous || now - previous > 2_000 {
            return Err(Status::DEVICE_ERROR.into());
        }
        if now > previous && start.is_none() {
            start = Some((now, counter));
        }
        if let Some((start_ms, start_counter)) = start {
            let elapsed_ms = now - start_ms;
            if elapsed_ms >= 2_000 {
                let ticks =
                    counter_delta(start_counter, counter, u64::MAX).ok_or(Status::DEVICE_ERROR)?;
                let frequency = u128::from(ticks) * 1_000 / u128::from(elapsed_ms);
                if frequency == 0 || frequency > u128::from(u64::MAX) {
                    return Err(Status::DEVICE_ERROR.into());
                }
                return Ok(frequency as u64);
            }
        }
        previous = now;
    }
    Err(Status::TIMEOUT.into())
}

#[cfg(test)]
mod tests {
    use super::counter_delta;

    #[test]
    fn counter_wrap_and_anomalies() {
        assert_eq!(counter_delta(250, 5, 255), Some(11));
        assert_eq!(counter_delta(10, 9, 255), None);
        assert_eq!(counter_delta(0, 256, 255), None);
        assert_eq!(counter_delta(u64::MAX - 2, 2, u64::MAX), Some(5));
    }
}
