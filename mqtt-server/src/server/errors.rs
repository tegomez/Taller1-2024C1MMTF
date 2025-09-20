// use std::{error, fmt};

// #[derive(Debug, PartialEq)]
// pub enum ServerError {
//     TimeoutError,
// }

// impl fmt::Display for ServerError {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         match *self {
//             ServerError::TimeoutError => {
//                 write!(f, "Client exceeded time waiting limit")
//             }
//         }
//     }
// }
// impl error::Error for ServerError {}
