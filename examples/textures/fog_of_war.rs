// Example have a bug

use raylib_rl::prelude::*;

const MAP_TILE_SIZE: usize = 32;
const PLAYER_SIZE: usize = 16;
const PLAYER_TILE_VISIBILITY: usize = 2;

#[derive(Default)]
struct Map {
  tiles_x: usize,
  tiles_y: usize,
  tile_ids: Vec<u8>,
  tile_fog: Vec<u8>,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - fog of war",
  );

  let mut map = Map {
    tiles_x: 25,
    tiles_y: 15,
    tile_ids: vec![0; 25 * 15],
    tile_fog: vec![0; 25 * 15],
  };

  for i in 0..map.tiles_y * map.tiles_x {
    map.tile_ids[i] = Random::get_value(0, 1) as u8;
  }

  let mut player_position = Vector2::new(180.0, 130.0);

  let fog_of_war = RenderTexture::load(map.tiles_x as i32, map.tiles_y as i32);
  fog_of_war.texture().set_filter(TextureFilter::Bilinear);
  fog_of_war.texture().set_wrap(TextureWrap::Clamp);

  window.set_target_fps(60);

  while !window.should_close() {
    player_position.x += if KeyboardKey::Right.is_down() {
      5.0
    } else if KeyboardKey::Left.is_down() {
      -5.0
    } else {
      0.0
    };

    player_position.y += if KeyboardKey::Down.is_down() {
      5.0
    } else if KeyboardKey::Up.is_down() {
      -5.0
    } else {
      0.0
    };

    if player_position.x < 0.0 {
      player_position.x = 0.0;
    } else if player_position.x as usize + PLAYER_SIZE > (map.tiles_x * MAP_TILE_SIZE) {
      player_position.x = (map.tiles_x * MAP_TILE_SIZE - PLAYER_SIZE) as f32;
    }
    if player_position.y < 0.0 {
      player_position.y = 0.0;
    } else if player_position.y as usize + PLAYER_SIZE > (map.tiles_y * MAP_TILE_SIZE) {
      player_position.y = (map.tiles_y * MAP_TILE_SIZE - PLAYER_SIZE) as f32;
    }

    for i in 0..map.tiles_x * map.tiles_y {
      if map.tile_fog[i] == 1 {
        map.tile_fog[i] = 2;
      }
    }

    let player_tile_x =
      ((player_position.x + MAP_TILE_SIZE as f32 / 2.0) / MAP_TILE_SIZE as f32) as i32;
    let player_tile_y =
      ((player_position.y + MAP_TILE_SIZE as f32 / 2.0) / MAP_TILE_SIZE as f32) as i32;

    for y in (player_tile_y - PLAYER_TILE_VISIBILITY as i32)
      ..(player_tile_y + PLAYER_TILE_VISIBILITY as i32)
    {
      for x in (player_tile_x - PLAYER_TILE_VISIBILITY as i32)
        ..(player_tile_x + PLAYER_TILE_VISIBILITY as i32)
      {
        if x >= 0 && x < map.tiles_x as i32 && y >= 0 && y < map.tiles_y as i32 {
          map.tile_fog[y as usize * map.tiles_x + x as usize] = 1;
        }
      }
    }

    fog_of_war.texture_mode(|| {
      window.clear_background(BLANK);
      for y in 0..map.tiles_y {
        for x in 0..map.tiles_x {
          if map.tile_fog[y * map.tiles_x + x] == 0 {
            Rectangle::new(x as f32, y as f32, 1.0, 1.0).draw(BLACK);
          } else if map.tile_fog[y * map.tiles_x + x] == 2 {
            Rectangle::new(x as f32, y as f32, 1.0, 1.0).draw(BLACK.fade(0.8));
          }
        }
      }
    });
    window.draw(|| {
      window.clear_background(RAYWHITE);

      for y in 0..map.tiles_y {
        for x in 0..map.tiles_x {
          Rectangle::new(
            (x * MAP_TILE_SIZE) as f32,
            (y * MAP_TILE_SIZE) as f32,
            MAP_TILE_SIZE as f32,
            MAP_TILE_SIZE as f32,
          )
          .draw(if map.tile_ids[y * map.tiles_x + x] == 0 {
            BLUE
          } else {
            BLUE.fade(0.9)
          });

          Rectangle::new(
            (x * MAP_TILE_SIZE) as f32,
            (y * MAP_TILE_SIZE) as f32,
            MAP_TILE_SIZE as f32,
            MAP_TILE_SIZE as f32,
          )
          .draw_border(DARKBLUE.fade(0.5));
        }
      }

      Rectangle::new(
        player_position.x,
        player_position.y,
        PLAYER_SIZE as f32,
        PLAYER_SIZE as f32,
      )
      .draw(RED);

      fog_of_war.texture().draw_pro(
        Rectangle::new(
          0.0,
          0.0,
          fog_of_war.texture().width() as f32,
          -fog_of_war.texture().height() as f32,
        ),
        Rectangle::new(
          0.0,
          0.0,
          (map.tiles_x * MAP_TILE_SIZE) as f32,
          (map.tiles_y * MAP_TILE_SIZE) as f32,
        ),
        Vector2::zero(),
        0.0,
        WHITE,
      );

      Text::new(
        &format!("Current tile: [{},{}]", player_tile_x, player_tile_y),
        20,
      )
      .draw(10, 10, RAYWHITE);

      Text::new("ARROW KEYS to move", 20).draw(10, SCREEN_HEIGHT - 25, RAYWHITE);
    });
  }
}
