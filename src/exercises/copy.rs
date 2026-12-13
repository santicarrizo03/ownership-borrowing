// 4. Copy: tipos que se copian automáticamente
// No todos los tipos utilizan Move.

// Los tipos simples como i32, f64 y bool implementan el comportamiento Copy.

// Ejemplo:

pub fn copy_example(){
  let cpu_usage = 75.5; // f64

  let another_cpu_usage = cpu_usage; // Aquí se copia el valor de cpu_usage a another_cpu_usage

  println!("CPU usage is: {}", cpu_usage);
  println!("Another CPU usage is: {}", another_cpu_usage);
}

// Esto funciona porque f64 se copia automáticamente.

// Tipo	Comportamiento habitual
// i32	Copy
// f64	Copy
// bool	Copy
// char	Copy
// String	Move
// Vec<T>	Move

// La diferencia es que Copy genera una copia del valor, mientras que Move transfiere la propiedad.