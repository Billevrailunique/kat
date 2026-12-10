use std::io::Result;
use std::io::ErrorKind;
use std::io::Error;

pub fn panic_on_error<T>(res : Result<T>) -> T{
    // prend un Result<T,E> renvoie un T et gère E
    match res {
        Ok(no_error) => no_error,
        Err(error) => {println!("{}", msg(error)); panic!("erreur non recouvrable")},
    }
}

pub fn continue_on_error<T>(res : Result<T>) -> Option<T> {
    match res {
        Ok(no_error) => Some(no_error),
        Err(error) => {
            println!("{}", msg(error));
            None
        },
    }
}

fn msg(err : Error) -> &'static str {
    match err.kind() {
        ErrorKind::NotFound => "file not found",
        ErrorKind::NotADirectory => "file is not a directory",
        ErrorKind::PermissionDenied => "not enough permission on the file",
        _ => panic!("erreur non géré : {err}"),
    }
}