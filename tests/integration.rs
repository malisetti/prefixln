use std::process::Command;

fn bin() -> String {
    env!("CARGO_BIN_EXE_prefixln").to_string()
}

fn is_local_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 19
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b' '
        && b[13] == b':'
        && b[16] == b':'
        && s.chars().all(|c| c.is_ascii_digit() || c == '-' || c == ':' || c == ' ')
}

fn is_utc_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 20
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && b[19] == b'Z'
        && s.chars()
            .all(|c| c.is_ascii_digit() || "-:TZ".contains(c))
}

#[test]
fn default_local_timestamp_and_double_space_before_line() {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("printf 'hello\\n' | {}", bin()))
        .output()
        .expect("shell pipe");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout.trim_end();
    let (ts, rest) = line.split_at(19);
    assert!(is_local_timestamp(ts), "bad timestamp: {ts}");
    assert_eq!(rest, "  hello");
}

#[test]
fn tag_flag_wraps_name_in_brackets_after_timestamp() {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("printf 'ping\\n' | {} --tag api", bin()))
        .output()
        .expect("shell pipe");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout.trim_end();
    let (ts, rest) = line.split_at(19);
    assert!(is_local_timestamp(ts), "bad timestamp: {ts}");
    assert_eq!(rest, " [api] ping");
}

#[test]
fn no_time_with_tag_omits_timestamp() {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("printf 'line\\n' | {} --tag worker --no-time", bin()))
        .output()
        .expect("shell pipe");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "[worker] line\n"
    );
}

#[test]
fn utc_flag_uses_iso8601_z_suffix() {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("printf 'evt\\n' | {} --utc", bin()))
        .output()
        .expect("shell pipe");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout.trim_end();
    let (ts, rest) = line.split_at(20);
    assert!(is_utc_timestamp(ts), "bad utc timestamp: {ts}");
    assert_eq!(rest, "  evt");
}
