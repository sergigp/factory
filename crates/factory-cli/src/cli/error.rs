/// Every failure a command can end with: the API's error, with a message
/// for the terminal and a stable code. With `--json` it is printed as
/// `{ "error": <message>, "code": <code> }`.
pub use factory_core::api::error::ApiError as CliError;
