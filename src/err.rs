use thiserror::Error as TError;

#[cfg(feature = "alloc")]
extern crate alloc;

#[derive(Debug, TError)]
pub enum Error {
    #[cfg(feature = "serialport")]
    /// `serialport` crate error
    #[error("serialport error: {0}")]
    SerialPort(#[from] serialport::Error),

    #[cfg(feature = "std")]
    /// I/O error
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[cfg(feature = "alloc")]
    /// Any other error
    #[error("{0}")]
    Custom(#[from] alloc::boxed::Box<dyn core::error::Error>),
}
