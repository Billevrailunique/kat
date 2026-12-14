/// structure de donnée équivalente à un bitset
// représente les paramètres passé à la fonction
pub struct KatOption(u8);

/// valeur en dur, représente l'option "-ih"
/// ignore les fichier et les répertoire commençant par "."
/// sauf répertoire courant et répertoire parant
const HID : u8 = 1<<0;

impl KatOption {
    /// renvoie une nouvelle structure vide 
    /// c.à.d, sans paramètre
    pub fn new()-> Self{
        KatOption(0u8)
    }

    /// sélectionne l'option "ignore hidden"
    /// une option ne peux pas être désélectionner
    pub fn set_ignore_hidden(&mut self) {
        self.0 |= HID;
    }

    /// renvoie vrai si l'option "ignore hidden" est sélectionner
    /// faux sinon
    pub fn is_ignore_hidden(&self)-> bool{
        self.0 & HID != 0
    }
}