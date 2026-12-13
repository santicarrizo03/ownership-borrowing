// 3. Move: transferencia de propiedad
// Este es uno de los conceptos centrales de Rust.

// Cuando asignamos un String a otra variable, normalmente no se copia el contenido: se transfiere su propiedad.

pub fn move_example() {
  let server_name2 = String::from("AWS-Web-Server-02");
  
  let another_name = server_name2; // Aquí se transfiere la propiedad de server_name2 a another_name

  println!("Server name is: {}", another_name);
}

// ¿Qué sucedió?
// Antes de la asignación
// server_name

// Propietario del String

// Después de let another_name = server_name;
// another_name
// Nuevo propietario

// server_name deja de ser válido para utilizar ese String.

// Por eso, este código genera un error:
// let server_name = String::from("AWS-Web-Server");

// let another_name = server_name;

// println!("{}", server_name); // Error


// El valor fue movido a another_name.

// Rust impide que utilices una variable después de haber transferido su propiedad.