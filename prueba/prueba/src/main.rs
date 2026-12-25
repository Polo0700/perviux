use perviux;
use std::io::Write;

fn main() {
    print!("Carpeta: ");
    std::io::stdout().flush().unwrap();
    let mut carpeta = String::new();
    std::io::stdin().read_line(&mut carpeta).expect("fallo de lectura");
    let carpeta = carpeta.trim();

    print!("Permisos (full/write/read/exe/writeR/...): ");
    std::io::stdout().flush().unwrap();
    let mut permisos = String::new();
    std::io::stdin().read_line(&mut permisos).expect("fallo de lectura");
    let permisos = permisos.trim();

    print!("Usuario (nombre o ownUser): ");
    std::io::stdout().flush().unwrap();
    let mut usuario = String::new();
    std::io::stdin().read_line(&mut usuario).expect("fallo de lectura");
    let usuario = usuario.trim();

    print!("Dominio (Elige el dominio): ");
    std::io::stdout().flush().unwrap();
    let mut dominio = String::new();
    std::io::stdin().read_line(&mut dominio).expect("fallo de lectura");
    let dominio = dominio.trim();
    println!("--- ANTES ---");
    let antes = perviux::checarpermisos(carpeta);
    println!("{}", antes[0]);

    let cambios = perviux::modificarpermisos(carpeta, permisos, usuario, dominio);
    println!("--- icacls dice ---");
    println!("{}", cambios[0]);

    println!("--- DESPUÉS ---");
    let despues = perviux::checarpermisos(carpeta);
    println!("{}", despues[0]);

}
