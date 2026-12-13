// 2. Diferencia entre String y &str
// Es importante distinguir estos dos tipos.
// Tipo	Característica
// String	Texto dinámico, con propiedad y posibilidad de modificación.
// &str	Referencia a una secuencia de texto, no posee el contenido.

// Ejemplo:

pub fn differences(){
  // String permite modificar el contenido:
  let mut server_name1: String = String::from("AWS-Web-Server");

  server_name1.push_str("-01");

  // En cambio, &str representa una referencia a texto y no permite modificar el contenido original.

  let region: &str = "us-east-1";

  println!("Server name is: {}", server_name1);
  println!("Region is: {}", region);
}