pub mod client;
pub mod client_handler;
pub mod config;
pub mod server;
mod topic;
mod topic_handler;
pub mod topic_message;
pub mod users_login;

pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
