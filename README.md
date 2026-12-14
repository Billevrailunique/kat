# Introduction

reproduit la fonction Unix "cat" en rust

# Fonctionnalité

affiche un nombre arbitraire de fichier de la façon suivante
```text
--------- toto.txt ---------
Hello World !
```

la fonction est récursive sur les répertoire et affiche correctement les fichiers binaires  

# Compilation

compile avec 

```bash
cargo build
```

# Exécution

s'exécute avec 

```bash
cargo run FILE1 FILE2 ... FILEn
```

où FILEi est un chemin vers un fichier ou un repertoire

# Option

exécuter avec l'option -ih (ignore hidden) pour ne pas afficher les fichiers et répertoire caché

```bash
cargo run -- -ih .. . .toto
```

Remarque : l'option ne prend pas en compte les répertoire courant et parent.

# Perspéctive

Le confort d'utilisation peut être amélioré.

Un gros TEMP dans la fonction cat_file dans le fichier src/gato.rs est à supprimé. Pour l'instant, la fonction panic si le nombre de byte lu dans le fichier et le nombre écris sur stdout diffère. Il est sûrement plus judicieux d'afficher tout ce qu'on peut lire en un minimum de system call. Et d'explicitement gérer l'erreur si c'est impossible.

Il manque des test.

# Ce que ce projet m'a apporté

- Une meilleur compréhension des fonction I/O en Rust
- Une introduction à la documenttation via ```cargo doc```
- Une meilleur gestion des Result et des erreurs
- Une introduction aux structures Peekable et Skip