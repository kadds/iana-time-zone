pub fn get_timezone_inner() -> Result<String, crate::GetTimezoneError> {
    Ok("Etc/UTC".into())
}
