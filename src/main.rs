mod exercises;




fn main() {
    //println!("Hello, world!");
    //exercises::ownership::ownership();
    //exercises::strings::differences();
    //exercises::moveexample::move_example();
    //exercises::copy::copy_example();
    exercises_borrow::borrowing::borrowing_example();
}

fn show_server_name(name: &String) {
    println!("Server: {}", name);
}

