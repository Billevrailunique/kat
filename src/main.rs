#![feature(io_error_more)]

mod error_handler;
mod gato;
mod kat_option;
use kat_option::KatOption;

use std::env::args;
use std::iter::Peekable;

/// appel le gestionnaire de fonction d'affichage pour chaque 
/// argument 
/// 
/// # Exemple
/// ```
/// let args = env::args();
/// let kat_option = KatOption::new();
/// iterate(args, kat_option);
/// ```
fn iterate(mut args : impl Iterator<Item = String>, kat_option : &KatOption){

    while let Some(arg) = args.next() {
        gato::kat(arg, kat_option.is_ignore_hidden());
    }
}

/// créer la structure représentant les options de la commande
/// Regarde sans consommer les arguments jusqu'à ce qu'ils
/// ne commencent plus par "-"
/// renvoie l'iterateur sans les options et la structure qui les représentent
/// 
/// # Panic
/// panic si un argument commence par "-" mais ne correspond pas
/// à un paramètre connu
/// 
/// # Exemple
/// ```
/// let args = vec![String::from("-ih"),String::from("toto")].iter();
/// let kat_option = KatOption::new();
/// kat_option.set_ignore_hidden();
/// assert_eq(option(args), (vec![String::from("toto")].iter().peekable(),kat_option));
/// ```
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

/// fonction de démarage
/// vérifie qu'il y ait au moins un argument
/// appel les fonction pour calculer les parammètres de la commande
/// et celle pour lancer l'itération sur les arguments
///
/// # Panic
/// panic si il y a strictement moins de 2 argumment
/// on suppose que le premier correspond au chemin vers 
/// l'exécutable et donc on l'ignore 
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
