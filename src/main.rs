mod error_handler;
mod gato;

use std::env;
use std::process::exit;
use std::fs;
use std::path::Path;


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

            if let Some(mt) =  error_handler::continue_on_error(fs::metadata(&path)) {
                gato::kat(&path, mt.is_dir(), ignore_hidden);   
            } else {
                continue;
            }
        }
    }

}
