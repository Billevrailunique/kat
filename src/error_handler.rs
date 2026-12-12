use std::io::Result;
use std::io::ErrorKind;
use std::io::Error;
use std::io;
use std::io::Write;

pub fn panic_on_error<T>(res : Result<T>) -> T{
    // prend un Result<T,E> renvoie un T et gère E
    match res {
        Ok(no_error) => no_error,
        Err(error) => {
            io::stderr()
            .write_all(msg(error))
            .expect("writing on stderr lead to an error"); 
            panic!("erreur non recouvrable")},
    }
}

pub fn continue_on_error<T>(res : Result<T>) -> Option<T> {
    match res {
        Ok(no_error) => Some(no_error),
        Err(error) => {
            io::stderr().write_all(msg(error)).expect("writing on stderr lead to an error");
            None
        },
    }
}

fn msg(err : Error) -> &'static [u8] {
    match err.kind() {
        ErrorKind::NotFound => b"file not found\n",
        ErrorKind::NotADirectory => b"file is not a directory\n",
        ErrorKind::PermissionDenied => b"not enough permission on the file\n",
        ErrorKind::InvalidData => panic!("non utf8 file sont géré normalement"),
        ErrorKind::FilesystemLoop => b"too many level of symlink",
        _ => panic!("erreur non géré : {err}"),
    }
}