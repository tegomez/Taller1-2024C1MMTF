#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_connection() {
        // Inicia el servidor en un thread separado
        let server_handle = thread::spawn(|| {
            let server_result = Server::new("8082");
            match server_result {
                Ok(mut server) => {
                    server.run();
                }
                Err(_) => {}
            }
        });

        // Espera un momento para asegurarse de que el servidor esté completamente iniciado
        thread::sleep(Duration::from_secs(1));

        // Configura el cliente para conectar al servidor
        let client = Client::new("127.0.0.1".to_string(), "8082".to_string());

        // Intenta conectar al servidor
        let connect_result = client.run();

        // Verifica que la conexión se haya realizado con éxito
        assert!(connect_result.is_ok(), "No se pudo establecer la conexión al servidor");

        // Espera a que el servidor termine antes de continuar
        server_handle.join().unwrap();
    }
}



