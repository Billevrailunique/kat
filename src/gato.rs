use crate::error_handler;

use std::path::Path;
use std::fs;
use std::io;
use std::io::Write;
use std::fs::File;
use std::io::Read;

/// affiche le contenu d'un fichier
/// 
/// # Erreur
/// affiche un message d'erreur si l'ouverture du fichier est impossible
/// (ex : n'existe pas, pas les bonnes permissions, ...)
/// Ou si il n'arrive pas à lire  ou à écrire le fichier correctement.
/// 
/// # Panic
/// TEMP - panic si le nombre de byte lu et écris diffère
/// panic si le nom du fichier n'est pas en UTF_8 si l'option ignore hidden est enclenché
/// 
/// # Exemple
/// ```
/// let p = Path::new(".toto.txt");
/// // ne fais rien
/// cat_file(p, true); 
/// // message d'erreur : file not found
/// cat_file(p, false);  
/// ```
fn cat_file(file : &Path, ignore_hidden : bool){
    
    if ignore_hidden {
        if let Some(filename) = file.file_name(){
            if filename.to_str().expect("invalid input").starts_with(".") {
                return;
            }
        } else {
            return;
        }
    }

    if let Some(f) = error_handler::continue_on_error(File::open(file)) {
        let mut reader = io::BufReader::new(f);
        let mut buf : Vec<u8> = Vec::new();
        if let Some(n) = error_handler::continue_on_error(reader.read_to_end(&mut buf)) {
            println!("--------- {} ---------", file.display());
            if let Some(m) = error_handler::continue_on_error(io::stdout().write(buf.as_mut())) {
                assert!(n==m); // TEMP - dans le future, écrire tout ce qu'on peut lire
            } else {
                return;
            }
        } else {
            return;
        }
    } else {
        return;
    }
}

/// parcour le répertoire 'rep', appel cat_file sur ses fichiers
/// et s'appelle récursivement sur les sous-répertoire
///
/// # Error
/// affiche un message d'erreur si le chemin n'existe pas,
/// si ce n'est pas un répertoire ou si il n'a pas les bonnes 
/// permission (liste non exhaustive)
///
/// # Panic
/// panic si le chemin contient des char non UTF-8 
/// si une entrée du répertoire renvoie une erreur
/// ou s'il est impossible d'obtenir son type  
///
/// # Exemple
/// ```
/// let p = Path::new(".");
/// // affiche le répertoire courant
/// cat_rep(p, true);
/// ```
fn cat_rep(rep : &Path, ignore_hidden : bool){

    if ignore_hidden {
        if let Some(filename) = rep.file_name(){
            if filename.to_str().expect("invalid input").starts_with(".") {
                return;
            }
        } else {
            return;
        }
    }

    if let Some(it) = error_handler::continue_on_error(fs::read_dir(rep)) {
        for entry_res in it {
            let entry = error_handler::panic_on_error(entry_res);

            let file_type = error_handler::panic_on_error(entry.file_type());

            if file_type.is_file() {
                cat_file(&entry.path().as_path(), ignore_hidden);
            }
            else { 
                cat_rep(&entry.path().as_path(), ignore_hidden);
            }
        }
    } else {
        return;
    }
}

/// analyse arg pour voir si il correspond bien au path d'un
/// fichier et initialise les appels récursif d'affichage
/// à partir de ce dit fichier 
///
/// # Erreur
/// affiche un message d'erreur si arg ne correspond pas
/// à un fichier viable.
/// Ou s'il est impossible d'obtenir ses metadata
///
/// # Exemple
/// ```
/// let s = String::from("argument");
/// // message d'erreur : file not found
/// kat(s, false);
/// let s = String::from(".");
/// // affiche le répertoire courant
/// kat(s, true);
/// ```
pub fn kat(arg : String, ignore_hidden : bool){
    
    let path = Path::new(&arg);
    if let Some(real_path) = error_handler::continue_on_error(path.canonicalize()) {
        if let Some(mt) = error_handler::continue_on_error(fs::metadata(&real_path)) {
            if mt.is_dir() {
                cat_rep(&real_path, ignore_hidden);
            }  else {
                cat_file(&real_path, ignore_hidden);
            }
        } else {
            return;
        }
    } else {
        return;
    }
}