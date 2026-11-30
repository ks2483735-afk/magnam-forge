// Input event handling (placeholder)
// Currently handled inline in app.rs
pub fn poll_event() -> anyhow::Result<Option<crossterm::event::Event>> {
    Ok(None)
}
