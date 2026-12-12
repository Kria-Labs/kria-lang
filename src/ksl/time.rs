use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::KslMemberKind;
use crate::vm::{StringValue, Value};

pub mod op {
    pub const WAIT: u16 = 0;
    pub const SLEEP: u16 = 1;
    pub const NOW: u16 = 2;
    pub const MONOTONIC: u16 = 3;
    pub const ELAPSED: u16 = 4;
    pub const DATETIME: u16 = 5;
    pub const DATE: u16 = 6;
}

static MONOTONIC_EPOCH: OnceLock<Instant> = OnceLock::new();

fn monotonic_nanos() -> i64 {
    let epoch = MONOTONIC_EPOCH.get_or_init(Instant::now);
    epoch.elapsed().as_nanos().min(i64::MAX as u128) as i64
}

pub fn resolve_member(member: &str) -> Result<KslMemberKind, String> {
    match member {
        "wait" => Ok(KslMemberKind::Function {
            op: op::WAIT,
            arity: 1,
            binds_ident_arg: false,
        }),
        "sleep" => Ok(KslMemberKind::Function {
            op: op::SLEEP,
            arity: 1,
            binds_ident_arg: false,
        }),
        "now" => Ok(KslMemberKind::Property { op: op::NOW }),
        "monotonic" => Ok(KslMemberKind::Function {
            op: op::MONOTONIC,
            arity: 1,
            binds_ident_arg: true,
        }),
        "elapsed" => Ok(KslMemberKind::Function {
            op: op::ELAPSED,
            arity: 1,
            binds_ident_arg: false,
        }),
        "datetime" => Ok(KslMemberKind::Property { op: op::DATETIME }),
        "date" => Ok(KslMemberKind::Property { op: op::DATE }),
        _ => Err(format!("Unknown member '{}' in ksl/time", member)),
    }
}

pub fn execute(op_id: u16, args: &[Value]) -> Result<Value, String> {
    match op_id {
        op::WAIT => {
            let arg = args
                .first()
                .ok_or_else(|| "time.wait() expects 1 argument (milliseconds)".to_string())?;
            let duration = duration_from_millis(arg)?;
            std::thread::sleep(duration);
            Ok(Value::Null)
        }
        op::SLEEP => {
            let arg = args
                .first()
                .ok_or_else(|| "time.sleep() expects 1 argument (seconds)".to_string())?;
            let duration = duration_from_secs(arg)?;
            std::thread::sleep(duration);
            Ok(Value::Null)
        }
        op::NOW => {
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| format!("System time error: {}", e))?
                .as_secs() as i64;
            Ok(Value::Number(secs))
        }
        op::MONOTONIC => Ok(Value::Number(monotonic_nanos())),
        op::ELAPSED => {
            let start = match args.first() {
                Some(Value::Number(ns)) => *ns,
                _ => {
                    return Err(
                        "time.elapsed() expects a monotonic timestamp created by time.monotonic()"
                            .to_string(),
                    );
                }
            };
            let now = monotonic_nanos();
            let elapsed_ms = (now.saturating_sub(start)) as f64 / 1_000_000.0;
            Ok(Value::Float(elapsed_ms))
        }
        op::DATETIME => {
            let (day, month, year, hour, minute, second) = current_local_datetime();
            Ok(Value::String(StringValue::from(format!(
                "{:02}.{:02}.{:04} {:02}:{:02}:{:02}",
                day, month, year, hour, minute, second
            ))))
        }
        op::DATE => {
            let (day, month, year, _, _, _) = current_local_datetime();
            Ok(Value::String(StringValue::from(format!(
                "{:02}.{:02}.{:04}",
                day, month, year
            ))))
        }
        _ => Err(format!("Unknown ksl/time operation {}", op_id)),
    }
}

fn duration_from_millis(value: &Value) -> Result<Duration, String> {
    match value {
        Value::Number(n) => {
            if *n < 0 {
                return Err("time.wait() requires a non-negative number of milliseconds".to_string());
            }
            Ok(Duration::from_millis(*n as u64))
        }
        Value::Float(n) if n.is_finite() && *n >= 0.0 => {
            Duration::try_from_secs_f64(*n / 1000.0)
                .map_err(|_| "time.wait() duration is too large".to_string())
        }
        Value::Float(_) => {
            Err("time.wait() requires a finite, non-negative number of milliseconds".to_string())
        }
        _ => Err("time.wait() requires a number (milliseconds)".to_string()),
    }
}

fn duration_from_secs(value: &Value) -> Result<Duration, String> {
    match value {
        Value::Number(n) => {
            if *n < 0 {
                return Err("time.sleep() requires a non-negative number of seconds".to_string());
            }
            Ok(Duration::from_secs(*n as u64))
        }
        Value::Float(n) if n.is_finite() && *n >= 0.0 => Duration::try_from_secs_f64(*n)
            .map_err(|_| "time.sleep() duration is too large".to_string()),
        Value::Float(_) => {
            Err("time.sleep() requires a finite, non-negative number of seconds".to_string())
        }
        _ => Err("time.sleep() requires a number (seconds)".to_string()),
    }
}

#[cfg(windows)]
fn current_local_datetime() -> (u16, u16, u16, u16, u16, u16) {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTimeWin {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
    }

    let mut st = SystemTimeWin::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    (st.day, st.month, st.year, st.hour, st.minute, st.second)
}

#[cfg(not(windows))]
fn current_local_datetime() -> (u16, u16, u16, u16, u16, u16) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = (rem / 3_600) as u16;
    let minute = ((rem % 3_600) / 60) as u16;
    let second = (rem % 60) as u16;

    // Howard Hinnant's civil-from-days algorithm (UTC).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u16;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u16;
    let year = (y + if m <= 2 { 1 } else { 0 }) as u16;
    (d, m, year, hour, minute, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_parsers_support_int_and_float() {
        assert_eq!(
            duration_from_millis(&Value::Number(10)).unwrap(),
            Duration::from_millis(10)
        );
        assert_eq!(
            duration_from_millis(&Value::Float(1.5)).unwrap(),
            Duration::from_secs_f64(0.0015)
        );
        assert_eq!(
            duration_from_secs(&Value::Number(2)).unwrap(),
            Duration::from_secs(2)
        );
        assert_eq!(
            duration_from_secs(&Value::Float(0.25)).unwrap(),
            Duration::from_millis(250)
        );
        assert!(duration_from_millis(&Value::Number(-1)).is_err());
        assert!(duration_from_secs(&Value::Float(-0.1)).is_err());
        assert!(duration_from_secs(&Value::Float(f64::NAN)).is_err());
    }

    #[test]
    fn time_getters_and_monotonic_work() {
        let ts = execute(op::NOW, &[]).unwrap();
        assert!(matches!(ts, Value::Number(n) if n > 1_700_000_000));

        let start = execute(op::MONOTONIC, &[]).unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let elapsed = execute(op::ELAPSED, &[start]).unwrap();
        assert!(matches!(elapsed, Value::Float(ms) if ms >= 1.0));

        let date = execute(op::DATE, &[]).unwrap();
        assert!(matches!(date, Value::String(s) if s.len() == 10 && s.as_str().chars().nth(2) == Some('.')));

        let datetime = execute(op::DATETIME, &[]).unwrap();
        assert!(matches!(datetime, Value::String(s) if s.len() == 19 && s.as_str().chars().nth(10) == Some(' ')));
    }
}
