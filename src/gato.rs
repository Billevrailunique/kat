use crate::error_handler;

use std::path::Path;
use std::fs;
use std::io;
use std::io::Write;
use std::fs::File;
use std::io::Read;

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