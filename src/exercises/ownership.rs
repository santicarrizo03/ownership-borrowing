// 1. ¿Qué es Ownership?
// Ownership significa propiedad.

// En Rust, cada valor tiene un propietario (owner), que es la variable responsable de ese valor.

// Existen tres reglas fundamentales:
// 1. Cada valor tiene un único propietario.
// 2. Solo puede existir un propietario a la vez.
// 3. Cuando el propietario sale de su ámbito (scope), el valor se libera.
// Veamos un ejemplo:

pub fn ownership() {
    let server_name = String::from("AWS-Web-Server");
    println!("Server name is: {}", server_name);
}

// Acá:
// - String::from() crea un texto almacenado dinámicamente en memoria.
// - server_name es el propietario de ese texto.
// - Cuando termina main(), Rust libera automáticamente la memoria correspondiente.
// No necesitás liberar manualmente ese espacio.