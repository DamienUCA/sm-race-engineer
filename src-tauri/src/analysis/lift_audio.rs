#[cfg(target_os = "windows")]
pub fn beep(kind: &str) -> Result<(), Box<dyn std::error::Error>> {
    use rodio::{source::SineWave, OutputStream, Sink, Source};
    use std::time::Duration;

    let (_stream, handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&handle)?;
    let hz = match kind {
        "late" => 880,
        "perfect" => 660,
        _ => 440,
    };
    let duration = match kind {
        "late" => 180,
        "perfect" => 80,
        _ => 120,
    };
    sink.append(SineWave::new(hz).take_duration(Duration::from_millis(duration)).amplify(0.20));
    sink.sleep_until_end();
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn beep(_kind: &str) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}
