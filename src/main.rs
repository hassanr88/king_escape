/*
By: Hassan Rana
Date: 2026-12-01
Program Details: A king that esacpes from the maze automatically when the enter button is clicked.
*/

mod modules;

use crate::modules::label::Label;
use crate::modules::still_image::StillImage;
use macroquad::prelude::*;
/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "King Escape".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Create walls using StillImage for colored rectangles
    let mut walls = Vec::new();
    let mut king_run = false;
    let lbl_start = Label::new("Press Enter to Start", 50.0, 350.0, 30);

    // Wall data: (x, y, width, height)
    let wall_data = vec![
        (0.0, 61.0, 237.0, 27.0),
        (230.0, 61.0, 43.0, 102.0),
        (104.0, 226.0, 246.0, 27.0),
        (418.0, 94.0, 17.0, 252.0),
        (-3.0, 160.0, 17.0, 168.0),
        (0.0, 328.0, 418.0, 18.0),
        (435.0, 97.0, 155.0, 18.0),
        (351.0, 9.0, 331.0, 18.0),
        (-7.0, 136.0, 237.0, 27.0),
        (334.0, 7.0, 17.0, 219.0),
        (680.0, 10.0, 17.0, 386.0),
        (553.0, 378.0, 135.0, 18.0),
        (536.0, 378.0, 17.0, 201.0),
        (320.0, 570.0, 237.0, 18.0),
        (320.0, 439.0, 17.0, 131.0),
        (418.0, 345.0, 17.0, 157.0),
        (100.0, 430.0, 237.0, 18.0),
        (99.0, 431.0, 17.0, 168.0),
        (-2.0, 346.0, 17.0, 245.0),
        (14.0, 346.0, 406.0, 18.0),
    ];

    // Create each wall as a StillImage using the wall.png texture
    for (x, y, width, height) in wall_data.iter() {
        let wall = StillImage::new("assets/wall.png", *width, *height, *x, *y, true, 1.0).await;
        walls.push(wall);
    }
    walls.push(StillImage::new("assets/end.png", 70.0, 59.0, 20.0, 541.0, true, 1.0).await);

    let mut king = StillImage::new("assets/king.png", 40.0, 40.0, 10.0, 10.0, true, 1.0).await;

    loop {
        clear_background(BLUE);
        if is_key_down(KeyCode::Enter) {
            king_run = true;
        }

        if king_run {
            let mut pos = king.pos();
            pos.x += 1.0;
            king.set_position(pos);
        }
        //Draw all walls and the king after updating the king's position
        for wall in &walls {
            wall.draw();
        }
        king.draw();

        if !king_run {
            lbl_start.draw();
        }

        next_frame().await;
    }
}
