use minifb::{MouseButton, MouseMode, Window};

pub fn afficher(grille: &Vec<Vec<bool>>, pixels: &mut Vec<u32>) {
    let largeur = grille[0].len();
    for (y, ligne) in grille.iter().enumerate() {
        for (x, &vivante) in ligne.iter().enumerate() {
            if x==0 && y==0{
                pixels[0]=0xFF0000
            }
            else{
            pixels[y * largeur + x] = if vivante { 0x00FF00 } else { 0x000000 };
        }
    }
}
}



