use drone::drone::Drone;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    //El primer argumento es el run
    if args.len() != 3 {
        eprintln!("Uso: {} <username> <password>", args[0]);
        std::process::exit(1);
    }

    let username = &args[1];
    let password = &args[2];

    let mut drone = Drone::new(r#"../drone/config.txt"#, username.clone(), password.clone());

    drone.run();
}
