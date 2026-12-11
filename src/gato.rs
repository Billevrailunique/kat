use crate::error_handler;

use std::path::Path;
use std::fs;

fn cat_file(file : &Path, _ignore_hidden : bool){
    // if ignore_hidden {
    //     let mut s : Vec<&str> = file.split("/").collect();
    //     if s.pop().unwrap_or("").starts_with(".") {
    //         return;
    //     }
    // }
    if let Some(s) = error_handler::continue_on_error(fs::read_to_string(file)) {
        println!("---------- {} ----------", file.display());
        print!("{s}");
    } else {
        return;
    }
}

fn cat_rep(rep : &Path, ignore_hidden : bool){

    // if ignore_hidden {
    //     let mut s : Vec<&str> = rep.split('/').collect();
    //     let s1 = s.pop().unwrap_or("");
    //     if s1.starts_with(".") && s1 != "." {
    //         return;
    //     }
    // }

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

    if let Some(mt) = error_handler::continue_on_error(fs::metadata(&path)) {
        if mt.is_dir() {
            cat_rep(path, ignore_hidden);
        }  else {
            cat_file(path, ignore_hidden);
        }
    } else {
        return;
    }
}