use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

#[derive(Debug)]
pub struct Usuario {
    nombre: String,
    contraseña: String,
}

impl Usuario {
    pub fn new(nombre: String, contraseña: String) -> Self {
        Self {
            nombre, contraseña
        }
    }

    pub fn cargar_usuarios(path: &str) -> io::Result<Vec<Usuario>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut usuarios = Vec::new();

        for line in reader.lines() {
            let line = line?;
            let mut parts = line.split(',');
            if let (Some(nombre), Some(contraseña)) = (parts.next(), parts.next()) {
                usuarios.push(Usuario::new(
                    nombre.trim().to_string(),
                    contraseña.trim().to_string(),
                ));
            }
        }

        Ok(usuarios)
    }

    pub fn autenticar(&self, nombre: &str, contraseña: &str) -> bool {
        self.nombre == nombre && self.contraseña == contraseña
    }
}
