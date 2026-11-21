use std::env;
use std::io;
use std::io::Write;
use std::process::exit;
use std::fs;

fn cat_file(file : &String){
    println!("------- {file} -------");

    // erreur file pas utf8 
    // erreur pas la permission read sur file
    let s = match fs::read_to_string(file) {
        Ok(e) => e,
        Err(_) => String::from("/!\\ NO PRINTABLE FILE /!\\\n"),
    };

    print!("{s}");
    
}

fn cat_rep(rep : &String, depth : usize){

    for wraped in fs::read_dir(rep).unwrap() {
        let entry = wraped.unwrap();
        if entry.metadata().unwrap().is_dir(){
            cat_rep(&entry.path().into_string().unwrap(), depth + 1);
        } 
        if entry.metadata().unwrap().is_file() {
            cat_file(&entry.path().into_string().unwrap());
        }
    }
}


fn main() {
    if env::args().len() == 1 {
        match write!(io::stderr(), "Usage : {} [FILE1 FILE2 ... FILEn]\n", env::args().next().unwrap()) {
            Ok(_) |
            Err(_) => exit(1),
        };
    }

    let depth = 0;

    for (i,arg) in env::args().enumerate() {
        if i != 0 {


            // erreur path ne corrspond pas à un fichier ou à un dossier
            // erreur pas la permission execute sur un dossier parents
            let mt = match fs::metadata(&arg) {
                Ok(e) => e,
                Err(_) => {
                    println!("{} n'a pas été trouvé", &arg); 
                    break;
                },
            };

            if mt.is_dir(){
                cat_rep(&arg, depth + 1);
            } 
            if mt.is_file() {
                cat_file(&arg);
            }
        }
    }

}
