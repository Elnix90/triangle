use palette::Srgb;
use std::{f32::consts::PI, thread::sleep, time::Duration};

const SCALE: i32 = 2;
const WIDTH: i32 = SCALE * 20;
const HEIGHT: i32 = SCALE * 10;

struct Vec2 {
	x: f32,
	y: f32,
}

fn main() {
	let step = 2.0 * PI / 3.0;
	let mut angle: f32 = 0.0;

	let col1 = Srgb::new(255u8, 0, 0);
	let col2 = Srgb::new(0, 255, 0);
	let col3 = Srgb::new(0, 0, 255);

	loop {
		let pos1 = Vec2 {
			x: (angle + step * 0.0).cos() * WIDTH as f32 / 2.0 + WIDTH as f32 / 2.0,
			y: (angle + step * 0.0).sin() * HEIGHT as f32 / 2.0 + HEIGHT as f32 / 2.0,
		};

		let pos2 = Vec2 {
			x: (angle + step * 1.0).cos() * WIDTH as f32 / 2.0 + WIDTH as f32 / 2.0,
			y: (angle + step * 1.0).sin() * HEIGHT as f32 / 2.0 + HEIGHT as f32 / 2.0,
		};

		let pos3 = Vec2 {
			x: (angle + step * 2.0).cos() * WIDTH as f32 / 2.0 + WIDTH as f32 / 2.0,
			y: (angle + step * 2.0).sin() * HEIGHT as f32 / 2.0 + HEIGHT as f32 / 2.0,
		};

		for y in 0..HEIGHT {
			for x in 0..WIDTH {
				let det = (pos1.x - pos3.x) * (pos2.y - pos3.y) - (pos2.x - pos3.x) * (pos1.y - pos3.y);
				let u1 = (pos2.y - pos3.y) * (x as f32 - pos3.x) / det - (pos2.x - pos3.x) * (y as f32 - pos3.y) / det;
				let u2 = (pos1.x - pos3.x) * (y as f32 - pos3.y) / det - (pos1.y - pos3.y) * (x as f32 - pos3.x) / det;
				let u3 = 1.0 - u1 - u2;

				if u1 < 0.0 || u1 > 1.0 || u2 < 0.0 || u2 > 1.0 || u3 < 0.0 || u3 > 1.0 {
					print!(" ");
				} else {
					let r = (u1 * col1.red as f32 + u2 * col2.red as f32 + u3 * col3.red as f32) as u8;
					let g = (u1 * col1.green as f32 + u2 * col2.green as f32 + u3 * col3.green as f32) as u8;
					let b = (u1 * col1.blue as f32 + u2 * col2.blue as f32 + u3 * col3.blue as f32) as u8;

					print!("\x1b[38;2;{};{};{}m█", r, g, b);
				}
			}
			println!();
		}

		angle += 0.01;
		sleep(Duration::from_millis(16));
		print!("\x1b[0m");
		print!("\x1b[{};A", HEIGHT);
		print!("\x1b[{};D", WIDTH);
	}
}
