use std::env;
use std::process::exit;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

fn cat_file(file : &Path, _ignore_hidden : bool){
    // if ignore_hidden {
    //     let mut s : Vec<&str> = file.split("/").collect();
    //     if s.pop().unwrap_or("").starts_with(".") {
    //         return;
    //     }
    // }
    
    // erreur file pas utf8 
    // erreur pas la permission read sur file

    let s = match fs::read_to_string(file) {
        Ok(e) => e,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {println!("/!\\ file {} not found /!\\", file.display()); return;},
            ErrorKind::PermissionDenied => String::from("permission denied\n"),
            _ => panic!("erreur non géré : {error}"),
        },
    };

    println!("------- {} -------", file.display());
    print!("{s}");
    
}

fn cat_rep(rep : &Path, ignore_hidden : bool){

    // if ignore_hidden {
    //     let mut s : Vec<&str> = rep.split('/').collect();
    //     let s1 = s.pop().unwrap_or("");
    //     if s1.starts_with(".") && s1 != "." {
    //         return;
    //     }
    // }

    let it_res = fs::read_dir(rep);

    let it = match it_res {
        Ok(k) => k,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {println!("{} n'a pas été trouvé", &rep.display()); return;},
            ErrorKind::NotADirectory => {println!("{} n'est pas un répertoir", &rep.display()); return;},
            ErrorKind::PermissionDenied => {println!("{} n'a pas les permissions nécessaire", &rep.display()); return;},
            _ => panic!("erreur non géré : {error}"),
        },
    };

    for entry_res in it {
        let entry = match entry_res {
            Ok(e) => e,
            Err(error) => panic!("erreur non géré : {error}"),
        };

        if let Ok(file_type) = entry.file_type(){

            if file_type.is_file() {
                cat_file(&entry.path().as_path(), ignore_hidden);
            }
            else if file_type.is_dir() { 
                cat_rep(&entry.path().as_path(), ignore_hidden);
            }
            else {
                panic!("unreachable code");
            }
        } else {
            panic!("erreur venant de file_type pour {}", entry.path().display());
        }
        
    }
}


fn main() {
    if env::args().len() == 1 {
        panic!("Usage : kat [-ih] [FILE1 FILE2 ... FILEn]\n");
    }

    let mut ignore_hidden = false;

    for (i,arg) in env::args().enumerate() {
        if i != 0 {
             
            if arg.starts_with("-") {
                if arg == "-ih"  {
                    ignore_hidden = true;
                    continue;
                } else {
                    println!("unknown parametre");
                    exit(1);
                }
            }

            let path = Path::new(&arg);

            // erreur path ne corrspond pas à un fichier ou à un dossier
            // erreur pas la permission execute sur un dossier parents
            let mt = match fs::metadata(&path) {
                Ok(e) => e,
                Err(erreur) => { match erreur.kind() {
                    ErrorKind::NotFound => println!("{} n'a pas été trouvé", &path.display()),
                    ErrorKind::PermissionDenied => println!("{} n'a pas les permissions nécessaires", &path.display()),
                    _ => panic!("erreur non géré : {erreur}"),
                }; continue; },
            };

            if mt.is_dir(){
                cat_rep(&path, ignore_hidden);
            } 
            if mt.is_file() {
                cat_file(&path, ignore_hidden);
            }
        }
    }

}
