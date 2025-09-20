use mqtt_server::server::Server;

pub fn main() {
    println!("Servidor iniciado...");

    let server_result = Server::new("config.txt");
    match server_result {
        Ok(mut server) => {
            server.run();
        }
        Err(e) => {
            println!("Error al iniciar el servidor {}", e);
        }
    }
}
