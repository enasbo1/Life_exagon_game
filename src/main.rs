use macroquad::prelude::*;
use macroquad::rand::{gen_range, srand};

const WORLD_SIZE: usize = 250;
const STEP_FREQUENCY: f64 = 1f64; // secondes entre deux générations
const SCREEN_SIZE: i32 = 1150;
const SCALE: f32 = SCREEN_SIZE as f32 / (WORLD_SIZE + 1) as f32;
const HALF_SQRT_3 : f32 = 0.8660254037844386f32;

fn window_conf() -> Conf {
    Conf {
        window_title: "Mon application".to_owned(),
        window_width: SCREEN_SIZE,
        window_height: (SCREEN_SIZE as f32 * HALF_SQRT_3) as i32,
        window_resizable: false,
        ..Default::default()
    }
}

fn random() -> f32 {
    gen_range(0.0, 1.0)
}

/// Centre à l'écran de la cellule d'indice `i` (une ligne sur deux est décalée).
fn get_center(i: usize) -> Vec2 {
    let (x, y) = (i / WORLD_SIZE, i % WORLD_SIZE);
    let x = x as f32 + (y % 2) as f32 / 2.0;
    vec2((x + 0.5) * SCALE, ((y as f32*HALF_SQRT_3) + 0.5) * SCALE)
}

fn life_game(cells: &[bool], i: usize) -> bool {
    let size = WORLD_SIZE as isize;
    let x = (i / WORLD_SIZE) as isize;
    let y = (i % WORLD_SIZE) as isize;
    let even = y % 2 == 0;
    let mut c = 0u32;

    for k in -2isize..=2 {
        for l in -2isize..=2 {
            if k == 0 && l == 0 {
                continue;
            }
            // Anneau intérieur : poids 4, anneau extérieur : poids 1
            let inner = k.abs() != 2 && l.abs() != 2;
            let (limit, weight) = if inner { (1, 4) } else { (2, 1) };
            let excluded_k = if even { limit } else { -limit };

            if l == 0 || k != excluded_k {
                let nx = (x + k).rem_euclid(size);
                let ny = (y + l).rem_euclid(size);
                if cells[(nx * size + ny) as usize] {
                    c += weight;
                }
            }
        }
    }

    let mut alive = cells[i];
    if !(c > 10 && c < 22) {
        alive = false;
    } else if !alive && c > 12 && c < 22 {
        alive = true;
    }
    if random() < 0.0001 {
        alive = !alive; // bruit quantique
    }


    alive
}

#[macroquad::main(window_conf)]
async fn main() {
    srand(macroquad::miniquad::date::now() as u64);

    let count = WORLD_SIZE * WORLD_SIZE;
    const GREY: Color = Color::from_rgba(100, 100, 100, 255);

    let mut cells: Vec<bool> = (0..count).map(|_| random() < 0.2).collect();
    let mut next = cells.clone();
    let mut cell_size = vec![0.0f32; count];
    let mut generation = 0u64;

    loop {
        let step = get_frame_time();

        let current = (get_time() / STEP_FREQUENCY) as u64;
        if current != generation {
            generation = current;
            for (i, cell) in next.iter_mut().enumerate() {
                *cell = life_game(&cells, i);
            }
            std::mem::swap(&mut cells, &mut next);
        }

        clear_background(WHITE);

        for (i, (size, &alive)) in cell_size.iter_mut().zip(&cells).enumerate() {
            *size = if alive {
                (*size + step / (STEP_FREQUENCY as f32 * 9.0)).min(1.5)
            } else {
                (*size - step / (STEP_FREQUENCY as f32 * 10.0)).max(0.2)
            };

            let center = get_center(i);
            let radius = *size * SCALE / 2.0;
            let sides = (radius * 2.5).ceil().clamp(4.0, 12.0) as u8;
            if alive {
                draw_poly(center.x, center.y, sides, radius+1.0, 0.0, GREY);
            }else{
                draw_poly_lines(center.x, center.y, sides, radius, 0.0, 1.0, GREY);
            }
        }

        next_frame().await;
    }
}