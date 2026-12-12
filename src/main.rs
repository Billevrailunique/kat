#![feature(io_error_more)]

mod error_handler;
mod gato;
mod kat_option;
use kat_option::KatOption;

use std::env::args;
use std::iter::Peekable;

fn iterate(mut args : impl Iterator<Item = String>, kat_option : &KatOption){

    while let Some(arg) = args.next() {
        gato::kat(arg, kat_option.is_ignore_hidden());
    }
}

fn option(args : impl Iterator<Item = String>) ->  (Peekable<impl Iterator<Item = String>>,KatOption){
    let mut res = KatOption::new();
    let mut p = args.peekable();
    while let Some(arg) = p.peek() {
        if arg.as_str().starts_with("-") {
            match arg.as_str() {
                "-ih" => res.set_ignore_hidden(),
                _ => panic!("unknown parameter"),
            };
            p.next();
        } else {
            break;
        }
    }
    return (p,res);
}


fn main() {
    if args().len() == 1 {
        panic!("Usage : kat [-ih] [FILE1 FILE2 ... FILEn]\n");
    }

    let args = args().skip(1).peekable();
    // 1er arg = path de l'exec (souvent)
    // est ce qu'il faudrait que je check si la valeur n'a pas été modifié ?
    
    let (args,kat_option) = option(args);

    iterate(args, &kat_option);   

}
