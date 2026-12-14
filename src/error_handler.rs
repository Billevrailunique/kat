use std::io::Result;
use std::io::ErrorKind;
use std::io::Error;
use std::io;
use std::io::Write;

/// prend un Result<T,E> renvoie un T, 
/// écris le message correspondant à E et panic
///
/// # Panic
/// panic à chaque appel
///
/// # Exemple
/// ```
/// let vache = io::Result(true);
/// assert_eq!(panic_on_error(vache), true);
/// // uncomment to panic
/// // let f = panic_on_error(File::open("toto"));
/// ```
pub fn panic_on_error<T>(res : Result<T>) -> T{
    match res {
        Ok(no_error) => no_error,
        Err(error) => {
            io::stderr()
            .write_all(msg(error))
            .expect("writing on stderr lead to an error"); 
            panic!("erreur non recouvrable")},
    }
}

/// unwrap l'argument, 
/// si Ok, la fonction renvoie Some de ce que contient Ok
/// sinon, écrit le bon message d'erreur et renvoie None
///
/// # Panic
/// panic si l'écriture sur stderr a rencontré une erreur
///
/// # Exemple
/// ```
/// let f_res = File::open("toto.txt");
/// assert_eq!(continue_on_error(f_res), None);
/// let res = io::Result(2);
/// assert_eq!(continue_on_error(res), Some(2));
/// ```
pub fn continue_on_error<T>(res : Result<T>) -> Option<T> {
    match res {
        Ok(no_error) => Some(no_error),
        Err(error) => {
            io::stderr().write_all(msg(error)).expect("writing on stderr lead to an error");
            None
        },
    }
}

/// renvoie la chaine de char décrivant l'erreur
///
/// # Panic 
/// panic si l'erreur n'est pas géré explicitement 
/// ou si elle est cencé être caduc (InvalidData)
///
/// # Exemple
/// ```rust
/// let e = ErrorKind::NotFound;
/// assert_eq!(msg(e), b"file not found\n");
/// ```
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