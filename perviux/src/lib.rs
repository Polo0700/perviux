use std::fmt::format;
use std::{collections::HashMap, process::Command};
const SISTEMA: &str = std::env::consts::OS;
use std::env;
pub fn permisos()-> Vec<String>{
    if (SISTEMA == "linux"){
        let mut cmd=Command::new("whoami");
        let mut caja = vec![];
        let output = cmd.output().expect("fail the command whoami");
        let resultado = String::from_utf8(output.stdout).unwrap();
        caja.push(resultado);
        return caja
    }
    else if (SISTEMA == "windows"){
        let mut cmd = Command::new("whoami");
        let mut caja =vec![];
        let salida = cmd.output().expect("fail the command whoami");
        let resultado= String::from_utf8(salida.stdout).unwrap();
        caja.push(resultado);
        return caja
    }
    else {
        let caja = vec![];
        return caja;
    }
}

/*
*
* @Return Vec<String> una lista con un string dentro
* lo puse asi porque no me dejaba 
*/
pub fn checarpermisos(carpeta: &str) -> Vec<String>{
    if (SISTEMA == "linux"){
        let cmd=Command::new("ls").arg("-ld").arg(carpeta).output().expect("Fail to execute ls");
        let mut caja = vec![];
        let resultado = String::from_utf8(cmd.stdout).unwrap();
        caja.push(resultado);
        return caja
    }
    else if (SISTEMA == "windows"){
        let mut caja =vec![];
        let cmd = Command::new("icacls").arg(carpeta).output().expect("Fail to windows reading permissions");
        let fi = String::from_utf8(cmd.stdout).unwrap();
        caja.push(fi);
        return caja 
    }
    else {
        let caja = vec![];
        return caja;
    }
}
fn generate_map()->HashMap<String, String>{
    let mut map = HashMap::new();
    if SISTEMA == "windows"{
        map.insert("full".to_owned(), "F".to_owned());
        map.insert("write".to_owned(), "W".to_owned());
        map.insert("writeX".to_owned(), "(W,X)".to_owned());
        map.insert("writeR".to_owned(), "(W,R)".to_owned());
        map.insert("read".to_owned(), "R".to_owned());
        map.insert("readX".to_owned(), "(R,X)".to_owned());
        map.insert("readW".to_owned(), "(R,W)".to_owned());
        map.insert("exe".to_owned(), "(X)".to_owned());
        map.insert("exeW".to_owned(), "(X,W)".to_owned());
        map.insert("exeR".to_owned(), "(X,R)".to_owned());
        map.insert("none".to_owned(), "N".to_owned());
        map.insert("remP".to_owned(),"remove".to_owned());
        map.insert("allRI".to_owned(),"allInheritanceRemove".to_owned());
        map.insert("allI".to_owned(),"allInheritance".to_owned());
    }
    if SISTEMA == "linux" {
        map.insert("n".to_owned(), "0".to_owned());
        map.insert("x".to_owned(), "1".to_owned());
        map.insert("w".to_owned(), "2".to_owned());
        map.insert("wx".to_owned(), "3".to_owned());
        map.insert("xw".to_owned(), "3".to_owned());
        map.insert("r".to_owned(), "4".to_owned());
        map.insert("rx".to_owned(), "5".to_owned());
        map.insert("xr".to_owned(), "5".to_owned());
        map.insert("rw".to_owned(), "6".to_owned());
        map.insert("wr".to_owned(), "6".to_owned());
        map.insert("f".to_owned(), "7".to_owned());
    }
    return map;
}
fn comprobar(lista:HashMap<String,String>, valor:Option<&str>)->String{
    if valor.is_some() {
        let result = valor.unwrap();
        match lista.get(result) {
            Some(p) => return p.to_string(),
            None => return "valor invalido".to_string()
        }
    }
    return "".to_string();
}
fn existe(valor:Option<&str>)->bool{
    if valor.is_some() {
        return true;
    }
    return false;
}
fn spliter(map:HashMap<String, String>,valor:&str)->String{
    if valor.is_empty(){
        return "valor invalido".to_owned();
    }
    let mut anterior="".to_owned();
    let mut contador=0;
    let partido = valor.split(",");
    for i in partido{
        if map.contains_key(i){
            contador +=1;
            let encontrar=map.get(i).unwrap();
            anterior.push_str(encontrar);
        }
        
    }
    if contador != 3 {
        return "valor invalido".to_owned(); 
    }
    else{
        return anterior;
    }
}
pub fn modificarpermisos(carpeta: &str, permisos: &str, usuario:&str, dominio:&str) ->Vec<String>{
    let mut caja = vec![];
    let map= generate_map();
    let convertido: Option<&str> = permisos.into();
    let verificado = comprobar(map.clone(), convertido);
    let mut usuarios = format!("{usuario}:");
    let mut dominiov=true;
    let mut dominioc="".to_string();

    if (SISTEMA == "linux") {
        let sumado= spliter(map, convertido.unwrap_or(""));
        if sumado == "valor invalido"{
            caja.push(sumado);
            return caja;
        }
        let cmd=Command::new("chmod").arg(sumado).arg(carpeta).output().expect("Fail execute chmod");
        let mut caja = vec![];
        let resultado = String::from_utf8(cmd.stdout).unwrap();
        caja.push(resultado);
        return caja
    }
    else if(SISTEMA == "windows") {
        if existe(dominio.into()) && dominio != "null"{
            dominioc=format!("{dominio}\\");
        }
        else {
            dominiov=false
        }
        if (usuario == "ownUser"){
            let user = env::var("USERNAME").unwrap();
            if !dominiov {
                usuarios = format!("{user}:");
            }
            else {
                usuarios=format!("{dominioc}{user}:");
            }
            let cmd = match verificado.as_str() {
                "allInheritanceRemove" => Command::new("icacls").arg(carpeta).arg("/inheritance:r").output().expect("Fail executing allRI"),
                "allInheritance" => Command::new("icacls").arg(carpeta).arg("/inheritance:e").output().expect("Fail executing allI"),
                "N"|"remove" => Command::new("icacls").arg(carpeta).arg("/remove").arg(user).output().expect("Fail executing remP"),
                "F"|"(X)"|"R"|"W"|"(W,X)"|"(W,R)"|"(R,W)"|"(R,X)"|"(X,R)"|"(X,W)" => Command::new("icacls").arg(carpeta).arg("/grant").arg(format!("{usuarios}{verificado}")).output().expect(&format!("Fail executing {verificado}")),
                _ => {
                    caja.push("valor invalido".to_owned());
                    return caja;
                }
            };
            let resultado = String::from_utf8(cmd.stdout).unwrap();
            caja.push(resultado);
            return caja
        }
        if !dominiov {
            usuarios = format!("{usuario}:");
        }
        else {
            usuarios=format!("{dominioc}{usuario}:");
        }
        let cmd = match verificado.as_str() {
            "allInheritanceRemove" => Command::new("icacls").arg(carpeta).arg("/inheritance:r").output().expect("Fail executing allRI"),
            "allInheritance" => Command::new("icacls").arg(carpeta).arg("/inheritance:e").output().expect("Fail executing allI"),
            "N"|"remove" => Command::new("icacls").arg(carpeta).arg("/remove").arg(usuario).output().expect("Fail executing remP"),
            "F"|"(X)"|"R"|"W"|"(W,X)"|"(W,R)"|"(R,W)"|"(R,X)"|"(X,R)"|"(X,W)" => Command::new("icacls").arg(carpeta).arg("/grant").arg(format!("{usuarios}{verificado}")).output().expect(&format!("Fail executing {verificado}")),
            _ => {
                caja.push("valor invalido".to_owned());
                    return caja;
                }
        };
        let resultado = String::from_utf8(cmd.stdout).unwrap();
        caja.push(resultado);
    };
    return caja;
}


pub fn sistema() -> &'static str{
    SISTEMA
}