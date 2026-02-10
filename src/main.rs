use macroquad::prelude::*;

const WINDOW_WIDTH: i32 = 1280;
const WINDOW_HEIGHT: i32 = 720;
const STAGE_WIDTH: f32 = 1500.0;
const GRAVITY: f32 = 2100.0;
const MOVE_SPEED: f32 = 320.0;
const JUMP_SPEED: f32 = 760.0;

const BG_TOP: Color = Color::new(0.08, 0.10, 0.18, 1.0);
const BG_BOTTOM: Color = Color::new(0.04, 0.05, 0.09, 1.0);
const MOUNTAIN_NEAR: Color = Color::new(0.12, 0.13, 0.22, 1.0);
const MOUNTAIN_FAR: Color = Color::new(0.09, 0.10, 0.17, 1.0);
const PLATFORM_COLOR: Color = Color::new(0.15, 0.18, 0.28, 1.0);
const PLATFORM_EDGE: Color = Color::new(0.27, 0.34, 0.47, 1.0);
const PLAYER_COLOR: Color = Color::new(0.93, 0.45, 0.53, 1.0);
const PLAYER_ACCENT: Color = Color::new(0.98, 0.70, 0.75, 1.0);
const NPC_COLOR: Color = Color::new(0.47, 0.78, 0.76, 1.0);
const NPC_ACCENT: Color = Color::new(0.73, 0.92, 0.90, 1.0);

#[derive(Clone, Copy)]
struct Actor {
    rect: Rect,
    velocity: Vec2,
    on_ground: bool,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Gyarados Baseline".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: true,
        ..Default::default()
    }
}

fn level_platforms() -> Vec<Rect> {
    vec![
        Rect::new(0.0, 655.0, STAGE_WIDTH, 100.0),
        Rect::new(110.0, 565.0, 220.0, 24.0),
        Rect::new(390.0, 500.0, 180.0, 24.0),
        Rect::new(650.0, 430.0, 210.0, 24.0),
        Rect::new(940.0, 515.0, 180.0, 24.0),
        Rect::new(1180.0, 455.0, 220.0, 24.0),
        Rect::new(-48.0, -120.0, 48.0, 880.0),
        Rect::new(STAGE_WIDTH, -120.0, 48.0, 880.0),
        Rect::new(-48.0, -120.0, STAGE_WIDTH + 96.0, 40.0),
    ]
}

fn draw_background(screen_w: f32, screen_h: f32) {
    let bands = 70;
    let band_h = screen_h / bands as f32;
    for i in 0..bands {
        let t = i as f32 / (bands - 1) as f32;
        let blend = |a: f32, b: f32| a + (b - a) * t;
        let color = Color::new(
            blend(BG_TOP.r, BG_BOTTOM.r),
            blend(BG_TOP.g, BG_BOTTOM.g),
            blend(BG_TOP.b, BG_BOTTOM.b),
            1.0,
        );
        draw_rectangle(0.0, i as f32 * band_h, screen_w, band_h + 1.0, color);
    }

    draw_triangle(
        vec2(-120.0, screen_h),
        vec2(280.0, 220.0),
        vec2(620.0, screen_h),
        MOUNTAIN_FAR,
    );
    draw_triangle(
        vec2(360.0, screen_h),
        vec2(770.0, 170.0),
        vec2(1080.0, screen_h),
        MOUNTAIN_FAR,
    );

    draw_triangle(
        vec2(-50.0, screen_h),
        vec2(420.0, 310.0),
        vec2(760.0, screen_h),
        MOUNTAIN_NEAR,
    );
    draw_triangle(
        vec2(540.0, screen_h),
        vec2(990.0, 260.0),
        vec2(1410.0, screen_h),
        MOUNTAIN_NEAR,
    );
}

fn draw_platform(platform: Rect) {
    draw_rectangle(
        platform.x.floor(),
        platform.y.floor(),
        platform.w.floor(),
        platform.h.floor(),
        PLATFORM_COLOR,
    );
    draw_rectangle(
        platform.x.floor(),
        platform.y.floor(),
        platform.w.floor(),
        4.0,
        PLATFORM_EDGE,
    );
}

fn resolve_vertical(actor: &mut Actor, platforms: &[Rect], dt: f32) {
    actor.velocity.y += GRAVITY * dt;
    actor.on_ground = false;
    actor.rect.y += actor.velocity.y * dt;

    for platform in platforms {
        if actor.rect.overlaps(platform) {
            if actor.velocity.y > 0.0 {
                actor.rect.y = platform.y - actor.rect.h;
                actor.velocity.y = 0.0;
                actor.on_ground = true;
            } else if actor.velocity.y < 0.0 {
                actor.rect.y = platform.y + platform.h;
                actor.velocity.y = 0.0;
            }
        }
    }
}

fn resolve_horizontal(actor: &mut Actor, platforms: &[Rect], dt: f32) {
    let prev_x = actor.rect.x;
    actor.rect.x += actor.velocity.x * dt;

    for platform in platforms {
        let actor_bottom = actor.rect.y + actor.rect.h;
        if actor_bottom <= platform.y + 2.0 {
            continue;
        }

        if actor.rect.overlaps(platform) {
            let prev_right = prev_x + actor.rect.w;
            let prev_left = prev_x;

            if actor.velocity.x > 0.0 && prev_right <= platform.x {
                actor.rect.x = platform.x - actor.rect.w;
            } else if actor.velocity.x < 0.0 && prev_left >= platform.x + platform.w {
                actor.rect.x = platform.x + platform.w;
            }

            if actor.rect.overlaps(platform) {
                actor.rect.x = prev_x;
            }

            actor.velocity.x = 0.0;
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut player = Actor {
        rect: Rect::new(120.0, 220.0, 40.0, 52.0),
        velocity: Vec2::ZERO,
        on_ground: false,
    };

    let npc = Rect::new(760.0, 380.0, 36.0, 48.0);
    let platforms = level_platforms();

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        let screen_w = screen_width();
        let screen_h = screen_height();

        let mut move_x = 0.0;
        if is_key_down(KeyCode::A) {
            move_x -= 1.0;
        }
        if is_key_down(KeyCode::D) {
            move_x += 1.0;
        }
        player.velocity.x = move_x * MOVE_SPEED;

        if (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::W)) && player.on_ground {
            player.velocity.y = -JUMP_SPEED;
            player.on_ground = false;
        }
        if is_key_down(KeyCode::S) && !player.on_ground {
            player.velocity.y += GRAVITY * dt * 0.55;
        }

        resolve_vertical(&mut player, &platforms, dt);
        resolve_horizontal(&mut player, &platforms, dt);

        if player.rect.y > screen_h + 200.0 {
            player.rect.x = 120.0;
            player.rect.y = 220.0;
            player.velocity = Vec2::ZERO;
            player.on_ground = false;
        }

        set_camera(&Camera2D {
            target: vec2(player.rect.x + player.rect.w * 0.5, screen_h * 0.45),
            zoom: vec2(2.0 / screen_w, 2.0 / screen_h),
            ..Default::default()
        });

        draw_background(screen_w, screen_h);

        for platform in &platforms {
            draw_platform(*platform);
        }

        let t = get_time() as f32;
        let bob_offset = (t * 2.7).sin() * 4.0;
        let npc_draw_y = (npc.y + bob_offset).floor();
        let blink = (t * 1.9).sin() > 0.985;
        let eye_h = if blink { 2.0 } else { 10.0 };

        draw_rectangle(npc.x.floor(), npc_draw_y, npc.w.floor(), npc.h.floor(), NPC_COLOR);
        draw_rectangle(npc.x.floor() + 8.0, npc_draw_y + 6.0, 20.0, eye_h, NPC_ACCENT);

        draw_rectangle(
            player.rect.x.floor(),
            player.rect.y.floor(),
            player.rect.w.floor(),
            player.rect.h.floor(),
            PLAYER_COLOR,
        );
        draw_rectangle(
            player.rect.x.floor() + 9.0,
            player.rect.y.floor() + 7.0,
            22.0,
            12.0,
            PLAYER_ACCENT,
        );

        set_default_camera();
        draw_text("A/D: move   W or SPACE: jump   S: fast-fall", 24.0, 34.0, 30.0, WHITE);
        draw_text("NPC Agent", 980.0, 135.0, 26.0, NPC_ACCENT);

        next_frame().await;
    }
}
