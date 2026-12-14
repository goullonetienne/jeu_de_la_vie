use std::thread;
use minifb::{Key, Scale, Window, WindowOptions, MouseButton, MouseMode};
use std::time::{Duration,Instant};
mod affichage;
use affichage::{afficher};
fn create_matrix(n: usize) -> Vec<Vec<bool>> {
	vec![vec![false; n]; n]
}

fn print_matrix(matrix: &Vec<Vec<bool>>) -> () {
    for line in matrix {
        for element in line {
            print!("{} ",element);
        }
        println!();
    }
    println!()
}

// fonction d'Etienne
fn change_case(i:usize,j:usize,tab: &Vec<Vec<bool>>)-> bool {
    let mut result = false;
    let case:bool = tab[i][j];
    if i==0 || j==0 || i ==tab.len() || j== tab.len() {
        return false
    }
    else{
            let mut comptage=0;
            if tab[i-1][j-1]==true{
                comptage+=1;
            }
            if tab[i-1][j]==true{
                comptage+=1;
            }
            if tab[i-1][j+1]==true{
                comptage+=1;
            }
            if tab[i][j-1]==true{
                comptage+=1;
            }
            if tab[i][j+1]==true{
                comptage+=1;
            }
            if tab[i+1][j-1]==true{
                comptage+=1;
            }
            if tab[i+1][j]==true{
                comptage+=1;
            }
            if tab[i+1][j+1]==true{
                comptage+=1;
            }
            if comptage==3 && case==false{
                result=true;
            }
            if case==true{
                if comptage==3 || comptage==2{
                    result=true;
                }
            }
        }
    return result
}

fn update(old: &Vec<Vec<bool>>, new: &mut Vec<Vec<bool>>) -> () {
    let n = old.len();
    for i in 0..n-1 {
        for j in 0..n-1 {
            new[i][j] = change_case(i,j,old);
        }
    }
}

fn play(matrix: &Vec<Vec<bool>>) -> Vec<Vec<bool>> {
    let n = matrix.len();
    let old = matrix.clone();
    let mut new = create_matrix(n);
    update(&old, &mut new);
    new
}


fn main() {
    let mut matrix = create_matrix(50);
    matrix[2][44] = true;
    matrix[3][42] = true;
    matrix[4][43] = true;
    matrix[4][44] = true;
    matrix[4][42] = true;

    //paramétrage du graphique
    let mut grille = matrix;
    let h = grille.len();
    let l = grille[0].len();
    let mut pixels = vec![0u32; l * h];

    let mut options = WindowOptions::default();
    options.scale = Scale::X32;
    let mut fenetre = Window::new("Jeu de la vie", l, h, options).unwrap();
    fenetre.set_target_fps(60);

    let mut en_pause = false;
    let mut clic_avant = false;
    let mut dernier_refresh = Instant::now();

    while fenetre.is_open() && !fenetre.is_key_down(Key::Escape) {
        let clic = fenetre.get_mouse_down(MouseButton::Left);
        if clic && !clic_avant {
            if let Some((x, y)) = fenetre.get_mouse_pos(MouseMode::Discard) {
                if x as usize == 0 && y as usize == 0 {
                    en_pause = !en_pause;
                }
            }
        }
        clic_avant = clic;

        if !en_pause && dernier_refresh.elapsed() >= Duration::from_millis(500) {
            grille = play(&grille);
            dernier_refresh = Instant::now();
        }

        afficher(&grille, &mut pixels);
        fenetre.update_with_buffer(&pixels, l, h).unwrap();
    }
}
