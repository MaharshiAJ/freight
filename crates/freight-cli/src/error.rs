use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum FreightCliError {
    #[error("this function is not yet implemented")]
    Unimplemented,
}
