use std::{error::Error as StdError, fmt, sync::PoisonError};

pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    
    BucketExists,
    
    BucketMissing,
    
    KeyValueMissing,
    
    IncompatibleValue,
    
    ReadOnlyTx,
    
    Io(std::io::Error),
    
    Sync(&'static str),
    
    InvalidDB(String),
    
    Alloc(std::alloc::LayoutError),
}

impl StdError for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Error { panic!("STUB: not implemented") }
}

impl From<std::alloc::LayoutError> for Error {
    fn from(err: std::alloc::LayoutError) -> Error { panic!("STUB: not implemented") }
}

impl<T> From<PoisonError<T>> for Error {
    fn from(_: PoisonError<T>) -> Error { panic!("STUB: not implemented") }
}

impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        assert_eq!(format!("{}", Error::BucketExists), "Bucket already exists");
        assert_eq!(format!("{}", Error::BucketMissing), "Bucket does not exist");
        assert_eq!(
            format!("{}", Error::KeyValueMissing),
            "Key / Value pair does not exist"
        );
        assert_eq!(
            format!("{}", Error::IncompatibleValue),
            "Value not compatible"
        );
        assert_eq!(
            format!("{}", Error::ReadOnlyTx),
            "Cannot write in a read-only transaction"
        );

        assert_eq!(
            format!(
                "{}",
                Error::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "oopsie"))
            ),
            "IO Error: oopsie"
        );
        assert_eq!(format!("{}", Error::Sync("abc")), "Sync Error: abc");
        assert_eq!(
            format!("{}", Error::InvalidDB(String::from("uh oh"))),
            "Invalid DB: uh oh"
        );
    }
}
