use std::fmt;
use tracing::error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Sqlx(sqlx::Error),
    Bcrypt(bcrypt::BcryptError),
    UsernameTaken,
    EmailTaken,
    UserNotFound,
    Email,
    Config(&'static str),
}

impl From<sqlx::Error> for Error {
    fn from(e: sqlx::Error) -> Self {
        let err = Error::Sqlx(e);
        error!(err = ?err, "Database error");
        err
    }
}

impl From<bcrypt::BcryptError> for Error {
    fn from(e: bcrypt::BcryptError) -> Self {
        let err = Error::Bcrypt(e);
        error!(err = ?err, "Bcrypt error");
        err
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}
