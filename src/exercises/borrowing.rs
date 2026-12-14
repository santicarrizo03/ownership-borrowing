

pub fn borrowing_example() {
  let server_name = String::from("AWS-Web-Server");

  show_server_name(&server_name); // Pasamos una referencia a server_name

  println!("Server name is: {}", server_name); // Podemos seguir usando server_name
}