use std::env;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

const WINDOW_WIDTH: i32 = 1280;
const WINDOW_HEIGHT: i32 = 720;
const STAGE_WIDTH: f32 = 1500.0;
const GRAVITY: f32 = 2100.0;
const MOVE_SPEED: f32 = 320.0;
const JUMP_SPEED: f32 = 760.0;
const NPC_INTERACT_DIST: f32 = 120.0;

const BG_TOP: Color = Color::new(0.08, 0.10, 0.18, 1.0);
const BG_BOTTOM: Color = Color::new(0.04, 0.05, 0.09, 1.0);
const MOUNTAIN_NEAR: Color = Color::new(0.12, 0.13, 0.22, 1.0);
const MOUNTAIN_FAR: Color = Color::new(0.09, 0.10, 0.17, 1.0);
const PLATFORM_COLOR: Color = Color::new(0.15, 0.18, 0.28, 1.0);
const PLATFORM_EDGE: Color = Color::new(0.27, 0.34, 0.47, 1.0);
const PLAYER_COLOR: Color = Color::new(0.94, 0.78, 0.18, 1.0);
const PLAYER_ACCENT: Color = Color::new(0.99, 0.89, 0.44, 1.0);
const PLAYER_SKIN: Color = Color::new(0.86, 0.66, 0.50, 1.0);
const PLAYER_HAIR: Color = Color::new(0.26, 0.16, 0.10, 1.0);
const PLAYER_BEARD: Color = Color::new(0.33, 0.21, 0.14, 1.0);
const PLAYER_PANTS: Color = Color::new(0.16, 0.24, 0.30, 1.0);
const PLAYER_BOOTS: Color = Color::new(0.10, 0.10, 0.12, 1.0);
const NPC_COLOR: Color = Color::new(0.82, 0.30, 0.24, 1.0);
const NPC_ACCENT: Color = Color::new(0.92, 0.45, 0.35, 1.0);
const NPC_DARK: Color = Color::new(0.58, 0.17, 0.15, 1.0);
const NPC_EYE: Color = Color::new(0.97, 0.96, 0.90, 1.0);
const NPC_SWEAT: Color = Color::new(0.58, 0.82, 0.98, 0.95);
const NPC_SWEAT_HIGHLIGHT: Color = Color::new(0.84, 0.95, 1.0, 0.95);

#[derive(Clone, Copy)]
struct Actor {
    rect: Rect,
    velocity: Vec2,
    on_ground: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UiMode {
    Gameplay,
    Chat,
    NewQuest,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NpcMode {
    Idle,
    Working,
}

#[derive(Clone, PartialEq, Eq)]
enum Speaker {
    Player,
    Npc,
    System,
}

#[derive(Clone)]
struct ChatEntry {
    speaker: Speaker,
    text: String,
}

#[derive(Clone)]
enum ChatRole {
    User,
    Assistant,
}

#[derive(Clone)]
struct ChatTurn {
    role: ChatRole,
    content: String,
}

struct Npc {
    id: usize,
    rect: Rect,
    mode: NpcMode,
    chat_log: Vec<ChatEntry>,
    turns: Vec<ChatTurn>,
}

struct PendingReply {
    npc_id: usize,
    receiver: Receiver<Result<String, String>>,
}

#[derive(Serialize)]
struct OpenAiRequest {
    model: String,
    temperature: f32,
    messages: Vec<OpenAiMessage>,
}

#[derive(Serialize)]
struct OpenAiMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct OpenAiResponse {
    choices: Vec<OpenAiChoice>,
}

#[derive(Deserialize)]
struct OpenAiChoice {
    message: OpenAiMessageResponse,
}

#[derive(Deserialize)]
struct OpenAiMessageResponse {
    content: String,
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

fn draw_background(screen_h: f32) {
    let stage_x = -48.0;
    let stage_w = STAGE_WIDTH + 96.0;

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
        draw_rectangle(stage_x, i as f32 * band_h, stage_w, band_h + 1.0, color);
    }

    draw_triangle(
        vec2(stage_x - 80.0, screen_h),
        vec2(stage_x + 280.0, 220.0),
        vec2(stage_x + 620.0, screen_h),
        MOUNTAIN_FAR,
    );
    draw_triangle(
        vec2(stage_x + 540.0, screen_h),
        vec2(stage_x + 930.0, 170.0),
        vec2(stage_x + 1280.0, screen_h),
        MOUNTAIN_FAR,
    );
    draw_triangle(
        vec2(stage_x + 980.0, screen_h),
        vec2(stage_x + 1360.0, 240.0),
        vec2(stage_x + stage_w + 50.0, screen_h),
        MOUNTAIN_FAR,
    );

    draw_triangle(
        vec2(stage_x - 20.0, screen_h),
        vec2(stage_x + 430.0, 310.0),
        vec2(stage_x + 780.0, screen_h),
        MOUNTAIN_NEAR,
    );
    draw_triangle(
        vec2(stage_x + 680.0, screen_h),
        vec2(stage_x + 1100.0, 260.0),
        vec2(stage_x + stage_w - 20.0, screen_h),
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

fn npc_center(npc: &Npc) -> Vec2 {
    vec2(npc.rect.x + npc.rect.w * 0.5, npc.rect.y + npc.rect.h * 0.5)
}

fn player_center(player: &Actor) -> Vec2 {
    vec2(
        player.rect.x + player.rect.w * 0.5,
        player.rect.y + player.rect.h * 0.5,
    )
}

fn nearest_npc(player: &Actor, npcs: &[Npc], max_distance: f32) -> Option<usize> {
    let p = player_center(player);
    npcs.iter()
        .map(|npc| {
            let dist = p.distance(npc_center(npc));
            (npc.id, dist)
        })
        .filter(|(_, dist)| *dist <= max_distance)
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(id, _)| id)
}

fn npc_index_by_id(npcs: &[Npc], id: usize) -> Option<usize> {
    npcs.iter().position(|npc| npc.id == id)
}

fn draw_sweat_bead(origin_x: f32, origin_y: f32, phase: f32) {
    let progress = phase.fract();
    let y = origin_y + progress * 12.0;
    let width = if progress < 0.35 { 2.0 } else { 3.0 };

    draw_rectangle(origin_x, y, width, 3.0, NPC_SWEAT);
    draw_rectangle(origin_x + 1.0, y - 1.0, 1.0, 1.0, NPC_SWEAT_HIGHLIGHT);
}

fn draw_npc(npc: &Npc, t: f32) {
    let working = npc.mode == NpcMode::Working;
    let bob_offset = if working {
        (t * 6.5).sin() * 1.2
    } else {
        (t * 2.7).sin() * 4.0
    };
    let npc_draw_y = (npc.rect.y + bob_offset).floor();
    let blink = !working && (t * 1.9).sin() > 0.985;
    let eye_h = if blink {
        2.0
    } else if working {
        6.0
    } else {
        10.0
    };
    let claw_sway = if working {
        (t * 11.0).sin() * 3.4
    } else {
        (t * 3.6).sin() * 2.0
    };

    let shell_x = npc.rect.x.floor();
    let shell_y = npc_draw_y + 10.0;
    let shell_w = npc.rect.w.floor();
    let shell_h = (npc.rect.h - 10.0).floor();

    draw_rectangle(shell_x, shell_y, shell_w, shell_h, NPC_COLOR);
    draw_rectangle(
        shell_x + 6.0,
        shell_y + 7.0,
        shell_w - 12.0,
        shell_h - 16.0,
        NPC_ACCENT,
    );
    draw_rectangle(
        shell_x + 5.0,
        shell_y + shell_h - 8.0,
        shell_w - 10.0,
        4.0,
        NPC_DARK,
    );

    draw_rectangle(shell_x + 4.0, npc_draw_y + 3.0, 6.0, 10.0, NPC_COLOR);
    draw_rectangle(
        shell_x + shell_w - 10.0,
        npc_draw_y + 3.0,
        6.0,
        10.0,
        NPC_COLOR,
    );
    draw_rectangle(shell_x + 4.0, npc_draw_y + 1.0, 6.0, eye_h, NPC_EYE);
    draw_rectangle(
        shell_x + shell_w - 10.0,
        npc_draw_y + 1.0,
        6.0,
        eye_h,
        NPC_EYE,
    );

    draw_rectangle(
        shell_x - 8.0 + claw_sway,
        shell_y + 9.0,
        10.0,
        8.0,
        NPC_COLOR,
    );
    draw_rectangle(
        shell_x - 14.0 + claw_sway,
        shell_y + 4.0,
        8.0,
        8.0,
        NPC_ACCENT,
    );
    draw_rectangle(
        shell_x + shell_w - 2.0 - claw_sway,
        shell_y + 9.0,
        10.0,
        8.0,
        NPC_COLOR,
    );
    draw_rectangle(
        shell_x + shell_w + 6.0 - claw_sway,
        shell_y + 4.0,
        8.0,
        8.0,
        NPC_ACCENT,
    );

    draw_rectangle(shell_x + 3.0, shell_y + shell_h - 3.0, 4.0, 8.0, NPC_DARK);
    draw_rectangle(shell_x + 10.0, shell_y + shell_h - 3.0, 4.0, 8.0, NPC_DARK);
    draw_rectangle(shell_x + 22.0, shell_y + shell_h - 3.0, 4.0, 8.0, NPC_DARK);
    draw_rectangle(shell_x + 29.0, shell_y + shell_h - 3.0, 4.0, 8.0, NPC_DARK);

    if working {
        let sweat_phase = t * 2.9;
        draw_sweat_bead(shell_x + 2.0, npc_draw_y + 3.0, sweat_phase);
        draw_sweat_bead(shell_x + shell_w - 5.0, npc_draw_y + 4.0, sweat_phase + 0.33);
        draw_sweat_bead(
            shell_x + shell_w * 0.5 - 1.0,
            npc_draw_y + 5.0,
            sweat_phase + 0.66,
        );
    }
}

fn draw_player(player: &Actor) {
    let px = player.rect.x.floor();
    let py = player.rect.y.floor();
    let facing_right = player.velocity.x >= 0.0;
    let stride = if player.on_ground {
        (get_time() as f32 * 12.0).sin() * player.velocity.x.abs() / MOVE_SPEED
    } else {
        0.0
    };

    draw_rectangle(px + 9.0, py + 0.0, 22.0, 4.0, PLAYER_COLOR);
    draw_rectangle(px + 7.0, py + 4.0, 26.0, 3.0, PLAYER_ACCENT);
    draw_rectangle(px + 10.0, py + 7.0, 20.0, 10.0, PLAYER_SKIN);
    draw_rectangle(px + 11.0, py + 7.0, 18.0, 3.0, PLAYER_HAIR);
    draw_rectangle(px + 13.0, py + 9.0, 2.0, 2.0, BLACK);
    draw_rectangle(px + 25.0, py + 9.0, 2.0, 2.0, BLACK);
    draw_rectangle(px + 11.0, py + 12.0, 18.0, 5.0, PLAYER_BEARD);

    draw_rectangle(px + 8.0, py + 17.0, 24.0, 18.0, PLAYER_COLOR);
    draw_rectangle(px + 12.0, py + 21.0, 16.0, 5.0, PLAYER_ACCENT);
    draw_rectangle(px + 18.0, py + 17.0, 4.0, 18.0, PLAYER_ACCENT);

    let arm_front_x = if facing_right { px + 28.0 } else { px + 6.0 };
    let arm_back_x = if facing_right { px + 6.0 } else { px + 28.0 };
    draw_rectangle(arm_back_x, py + 19.0, 4.0, 11.0, PLAYER_COLOR);
    draw_rectangle(arm_front_x, py + 19.0, 4.0, 11.0, PLAYER_COLOR);
    draw_rectangle(arm_back_x, py + 30.0, 4.0, 3.0, PLAYER_SKIN);
    draw_rectangle(arm_front_x, py + 30.0, 4.0, 3.0, PLAYER_SKIN);

    draw_rectangle(px + 10.0, py + 35.0, 8.0, 9.0, PLAYER_PANTS);
    draw_rectangle(px + 22.0, py + 35.0, 8.0, 9.0, PLAYER_PANTS);

    draw_rectangle(px + 10.0, py + 44.0 + stride, 8.0, 6.0, PLAYER_PANTS);
    draw_rectangle(px + 22.0, py + 44.0 - stride, 8.0, 6.0, PLAYER_PANTS);

    draw_rectangle(px + 9.0, py + 50.0 + stride, 10.0, 2.0, PLAYER_BOOTS);
    draw_rectangle(px + 21.0, py + 50.0 - stride, 10.0, 2.0, PLAYER_BOOTS);
}

fn process_text_input(text: &mut String, max_len: usize, submit_on_enter: bool) -> bool {
    while let Some(ch) = get_char_pressed() {
        if ch == '\n' || ch == '\r' {
            continue;
        }
        if !ch.is_control() && text.len() < max_len {
            text.push(ch);
        }
    }

    if is_key_pressed(KeyCode::Backspace) {
        text.pop();
    }

    if is_key_pressed(KeyCode::Enter) {
        let shift_down = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        if shift_down && text.len() < max_len {
            text.push('\n');
            return false;
        }
        return submit_on_enter;
    }

    false
}

fn wrap_text(input: &str, width: f32, font_size: u16) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in input.split('\n') {
        if paragraph.trim().is_empty() {
            lines.push(String::new());
            continue;
        }

        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{} {}", current, word)
            };
            let measured = measure_text(&candidate, None, font_size, 1.0);
            if measured.width > width && !current.is_empty() {
                lines.push(current);
                current = word.to_string();
            } else {
                current = candidate;
            }
        }

        if !current.is_empty() {
            lines.push(current);
        }
    }
    lines
}

fn draw_wrapped_block(
    text: &str,
    x: f32,
    y: f32,
    max_width: f32,
    font_size: u16,
    color: Color,
) -> f32 {
    let lines = wrap_text(text, max_width, font_size);
    let line_h = f32::from(font_size) + 4.0;
    for (i, line) in lines.iter().enumerate() {
        draw_text(line, x, y + i as f32 * line_h, f32::from(font_size), color);
    }
    lines.len() as f32 * line_h
}

fn chat_role_str(role: &ChatRole) -> &'static str {
    match role {
        ChatRole::User => "user",
        ChatRole::Assistant => "assistant",
    }
}

fn fetch_npc_reply(api_key: &str, turns: &[ChatTurn]) -> Result<String, String> {
    let mut messages = vec![OpenAiMessage {
        role: "system".to_owned(),
        content: "You are a helpful crab NPC in a platformer game. Keep replies concise, practical, and in-character as a crab.".to_owned(),
    }];

    for turn in turns {
        messages.push(OpenAiMessage {
            role: chat_role_str(&turn.role).to_owned(),
            content: turn.content.clone(),
        });
    }

    let body = OpenAiRequest {
        model: "gpt-4o-mini".to_owned(),
        temperature: 0.7,
        messages,
    };

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|err| format!("Failed to build HTTP client: {err}"))?;

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .map_err(|err| format!("OpenAI request failed: {err}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response
            .text()
            .unwrap_or_else(|_| "Unable to read error body".to_owned());
        return Err(format!("OpenAI error {status}: {body}"));
    }

    let parsed: OpenAiResponse = response
        .json()
        .map_err(|err| format!("Failed to parse OpenAI response: {err}"))?;

    let answer = parsed
        .choices
        .first()
        .map(|choice| choice.message.content.trim().to_owned())
        .unwrap_or_default();

    if answer.is_empty() {
        Err("OpenAI returned an empty response".to_owned())
    } else {
        Ok(answer)
    }
}

fn open_chat_tab(open_tabs: &mut Vec<usize>, active_tab: &mut usize, npc_id: usize) {
    if let Some(existing) = open_tabs.iter().position(|id| *id == npc_id) {
        *active_tab = existing;
        return;
    }
    open_tabs.push(npc_id);
    *active_tab = open_tabs.len().saturating_sub(1);
}

fn spawn_quest_npc(
    next_npc_id: &mut usize,
    player: &Actor,
    npcs: &mut Vec<Npc>,
    quest: &str,
) -> usize {
    let mut spawn_x = 800.0;
    let spawn_y = 607.0;
    for _ in 0..80 {
        let x = macroquad::rand::gen_range(80.0, STAGE_WIDTH - 120.0);
        let candidate = vec2(x + 18.0, spawn_y + 24.0);
        let too_close_to_npc = npcs
            .iter()
            .any(|npc| candidate.distance(npc_center(npc)) < 130.0);
        let too_close_to_player = candidate.distance(player_center(player)) < 150.0;
        if !too_close_to_npc && !too_close_to_player {
            spawn_x = x;
            break;
        }
    }

    let npc_id = *next_npc_id;
    *next_npc_id += 1;
    let mut npc = Npc {
        id: npc_id,
        rect: Rect::new(spawn_x, spawn_y, 36.0, 48.0),
        mode: NpcMode::Working,
        chat_log: Vec::new(),
        turns: Vec::new(),
    };
    npc.chat_log.push(ChatEntry {
        speaker: Speaker::Npc,
        text: "I'll get on that!".to_owned(),
    });
    npc.chat_log.push(ChatEntry {
        speaker: Speaker::System,
        text: format!("Quest accepted: {}", quest.trim()),
    });
    npcs.push(npc);
    npc_id
}

#[macroquad::main(window_conf)]
async fn main() {
    let _ = dotenvy::dotenv();
    let api_key = env::var("OAI_KEY").ok();

    let mut player = Actor {
        rect: Rect::new(120.0, 220.0, 40.0, 52.0),
        velocity: Vec2::ZERO,
        on_ground: false,
    };

    let mut next_npc_id = 2;
    let mut npcs = vec![Npc {
        id: 1,
        rect: Rect::new(760.0, 380.0, 36.0, 48.0),
        mode: NpcMode::Idle,
        chat_log: vec![ChatEntry {
            speaker: Speaker::Npc,
            text: "Hey there. Need help with something?".to_owned(),
        }],
        turns: Vec::new(),
    }];

    let platforms = level_platforms();
    let mut ui_mode = UiMode::Gameplay;
    let mut chat_input = String::new();
    let mut quest_input = String::new();
    let mut open_tabs: Vec<usize> = Vec::new();
    let mut active_tab: usize = 0;
    let mut pending_reply: Option<PendingReply> = None;

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        let screen_w = screen_width();
        let screen_h = screen_height();

        if is_key_pressed(KeyCode::Escape) {
            ui_mode = UiMode::Gameplay;
        }

        if let Some(pending) = &pending_reply {
            if let Ok(result) = pending.receiver.try_recv() {
                if let Some(index) = npc_index_by_id(&npcs, pending.npc_id) {
                    match result {
                        Ok(reply) => {
                            npcs[index].turns.push(ChatTurn {
                                role: ChatRole::Assistant,
                                content: reply.clone(),
                            });
                            npcs[index].chat_log.push(ChatEntry {
                                speaker: Speaker::Npc,
                                text: reply,
                            });
                            if npcs[index].mode == NpcMode::Working {
                                npcs[index].mode = NpcMode::Idle;
                            }
                        }
                        Err(error) => {
                            npcs[index].chat_log.push(ChatEntry {
                                speaker: Speaker::System,
                                text: error,
                            });
                        }
                    }
                }
                pending_reply = None;
            }
        }

        match ui_mode {
            UiMode::Gameplay => {
                let mut move_x = 0.0;
                if is_key_down(KeyCode::A) {
                    move_x -= 1.0;
                }
                if is_key_down(KeyCode::D) {
                    move_x += 1.0;
                }
                player.velocity.x = move_x * MOVE_SPEED;

                if (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::W))
                    && player.on_ground
                {
                    player.velocity.y = -JUMP_SPEED;
                    player.on_ground = false;
                }
                if is_key_down(KeyCode::S) && !player.on_ground {
                    player.velocity.y += GRAVITY * dt * 0.55;
                }

                if is_key_pressed(KeyCode::Q) {
                    quest_input.clear();
                    ui_mode = UiMode::NewQuest;
                }

                if is_key_pressed(KeyCode::T)
                    && let Some(npc_id) = nearest_npc(&player, &npcs, NPC_INTERACT_DIST)
                {
                    open_chat_tab(&mut open_tabs, &mut active_tab, npc_id);
                    chat_input.clear();
                    ui_mode = UiMode::Chat;
                }

                resolve_vertical(&mut player, &platforms, dt);
                resolve_horizontal(&mut player, &platforms, dt);
            }
            UiMode::Chat => {
                player.velocity = Vec2::ZERO;
                let submitted = process_text_input(&mut chat_input, 3000, true);
                if is_key_pressed(KeyCode::Tab) && !open_tabs.is_empty() {
                    active_tab = (active_tab + 1) % open_tabs.len();
                }
                if submitted {
                    let message = chat_input.trim().to_owned();
                    chat_input.clear();

                    if !message.is_empty() && pending_reply.is_none() && !open_tabs.is_empty() {
                        let npc_id = open_tabs[active_tab];
                        if let Some(npc_index) = npc_index_by_id(&npcs, npc_id) {
                            npcs[npc_index].chat_log.push(ChatEntry {
                                speaker: Speaker::Player,
                                text: message.clone(),
                            });
                            npcs[npc_index].turns.push(ChatTurn {
                                role: ChatRole::User,
                                content: message,
                            });
                            npcs[npc_index].mode = NpcMode::Working;

                            if let Some(key) = api_key.clone() {
                                let turns = npcs[npc_index].turns.clone();
                                let (tx, rx) = mpsc::channel();
                                thread::spawn(move || {
                                    let _ = tx.send(fetch_npc_reply(&key, &turns));
                                });
                                pending_reply = Some(PendingReply {
                                    npc_id,
                                    receiver: rx,
                                });
                            } else {
                                npcs[npc_index].chat_log.push(ChatEntry {
                                    speaker: Speaker::System,
                                    text: "Missing OAI_KEY. Add it to your .env file to enable NPC chat.".to_owned(),
                                });
                            }
                        }
                    }
                }
            }
            UiMode::NewQuest => {
                player.velocity = Vec2::ZERO;
                let submitted = process_text_input(&mut quest_input, 2000, true);
                if submitted {
                    let quest = quest_input.trim().to_owned();
                    if !quest.is_empty() {
                        let npc_id = spawn_quest_npc(&mut next_npc_id, &player, &mut npcs, &quest);
                        open_chat_tab(&mut open_tabs, &mut active_tab, npc_id);
                    }
                    quest_input.clear();
                    ui_mode = UiMode::Gameplay;
                }
            }
        }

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

        draw_background(screen_h);

        for platform in &platforms {
            draw_platform(*platform);
        }

        let t = get_time() as f32;
        for npc in &npcs {
            draw_npc(npc, t);
        }

        draw_player(&player);

        if ui_mode == UiMode::NewQuest {
            let mark_x = player.rect.x + player.rect.w * 0.5;
            let mark_y = player.rect.y - 26.0;
            draw_rectangle(mark_x - 6.0, mark_y, 12.0, 18.0, YELLOW);
            draw_rectangle(mark_x - 2.0, mark_y + 19.0, 4.0, 4.0, YELLOW);
        }

        if ui_mode == UiMode::Gameplay
            && let Some(npc_id) = nearest_npc(&player, &npcs, NPC_INTERACT_DIST)
            && let Some(index) = npc_index_by_id(&npcs, npc_id)
        {
            let npc = &npcs[index];
            draw_text(
                "Press T to talk",
                npc.rect.x - 35.0,
                npc.rect.y - 16.0,
                24.0,
                WHITE,
            );
        }

        set_default_camera();

        draw_text(
            "A/D: move   W or SPACE: jump   S: fast-fall   Q: new quest",
            24.0,
            34.0,
            30.0,
            WHITE,
        );

        if ui_mode == UiMode::Chat {
            let panel_x = 70.0;
            let panel_y = 70.0;
            let panel_w = screen_w - 140.0;
            let panel_h = screen_h - 140.0;

            draw_rectangle(
                0.0,
                0.0,
                screen_w,
                screen_h,
                Color::new(0.0, 0.0, 0.0, 0.45),
            );
            draw_rectangle(
                panel_x,
                panel_y,
                panel_w,
                panel_h,
                Color::new(0.09, 0.11, 0.16, 0.97),
            );
            draw_rectangle_lines(panel_x, panel_y, panel_w, panel_h, 2.0, NPC_ACCENT);

            let tab_y = panel_y + 12.0;
            for (idx, npc_id) in open_tabs.iter().enumerate() {
                let tx = panel_x + 16.0 + idx as f32 * 130.0;
                let active = idx == active_tab;
                draw_rectangle(
                    tx,
                    tab_y,
                    120.0,
                    28.0,
                    if active {
                        Color::new(0.77, 0.39, 0.27, 0.95)
                    } else {
                        Color::new(0.22, 0.25, 0.35, 0.95)
                    },
                );
                draw_text(
                    &format!("Crab #{}", npc_id),
                    tx + 10.0,
                    tab_y + 20.0,
                    22.0,
                    WHITE,
                );
            }

            let log_x = panel_x + 20.0;
            let log_y = panel_y + 56.0;
            let log_w = panel_w - 40.0;
            let log_h = panel_h - 220.0;
            draw_rectangle(
                log_x,
                log_y,
                log_w,
                log_h,
                Color::new(0.05, 0.06, 0.10, 0.92),
            );

            if !open_tabs.is_empty() {
                let npc_id = open_tabs[active_tab.min(open_tabs.len() - 1)];
                if let Some(index) = npc_index_by_id(&npcs, npc_id) {
                    let mut y = log_y + 26.0;
                    let max_message_w = log_w - 34.0;
                    for entry in npcs[index].chat_log.iter().rev().take(8).rev() {
                        let (prefix, color) = match entry.speaker {
                            Speaker::Player => ("You", Color::new(0.73, 0.86, 0.99, 1.0)),
                            Speaker::Npc => ("Crab", Color::new(1.0, 0.76, 0.66, 1.0)),
                            Speaker::System => ("System", Color::new(0.94, 0.94, 0.56, 1.0)),
                        };
                        draw_text(prefix, log_x + 12.0, y, 24.0, color);
                        y += 26.0;
                        y += draw_wrapped_block(
                            &entry.text,
                            log_x + 12.0,
                            y,
                            max_message_w,
                            22,
                            Color::new(0.95, 0.95, 0.95, 1.0),
                        );
                        y += 10.0;
                        if y > log_y + log_h - 40.0 {
                            break;
                        }
                    }
                }
            }

            if let Some(pending) = &pending_reply
                && !open_tabs.is_empty()
                && open_tabs[active_tab] == pending.npc_id
            {
                draw_text(
                    "Crab is thinking...",
                    log_x + 12.0,
                    log_y + log_h - 16.0,
                    22.0,
                    YELLOW,
                );
            }

            let input_x = panel_x + 20.0;
            let input_y = panel_y + panel_h - 142.0;
            let input_w = panel_w - 40.0;
            let input_h = 112.0;
            draw_rectangle(
                input_x,
                input_y,
                input_w,
                input_h,
                Color::new(0.07, 0.08, 0.13, 1.0),
            );
            draw_rectangle_lines(input_x, input_y, input_w, input_h, 2.0, NPC_ACCENT);
            draw_wrapped_block(
                &chat_input,
                input_x + 10.0,
                input_y + 28.0,
                input_w - 20.0,
                22,
                WHITE,
            );

            draw_text(
                "Enter: send   Shift+Enter: new line   Tab: switch tab   Esc: close",
                panel_x + 20.0,
                panel_y + panel_h - 12.0,
                22.0,
                Color::new(0.90, 0.90, 0.93, 1.0),
            );
        }

        if ui_mode == UiMode::NewQuest {
            let panel_w = (screen_w - 200.0).max(460.0);
            let panel_h = 260.0;
            let panel_x = (screen_w - panel_w) * 0.5;
            let panel_y = (screen_h - panel_h) * 0.5;
            draw_rectangle(
                0.0,
                0.0,
                screen_w,
                screen_h,
                Color::new(0.0, 0.0, 0.0, 0.40),
            );
            draw_rectangle(
                panel_x,
                panel_y,
                panel_w,
                panel_h,
                Color::new(0.18, 0.15, 0.04, 0.98),
            );
            draw_rectangle_lines(panel_x, panel_y, panel_w, panel_h, 3.0, YELLOW);
            draw_text("New Quest", panel_x + 18.0, panel_y + 34.0, 32.0, YELLOW);

            let input_x = panel_x + 18.0;
            let input_y = panel_y + 52.0;
            let input_w = panel_w - 36.0;
            let input_h = 154.0;
            draw_rectangle(
                input_x,
                input_y,
                input_w,
                input_h,
                Color::new(0.11, 0.10, 0.03, 1.0),
            );
            draw_wrapped_block(
                &quest_input,
                input_x + 10.0,
                input_y + 28.0,
                input_w - 20.0,
                22,
                WHITE,
            );

            draw_text(
                "Describe the quest. Enter submits, Shift+Enter adds a line, Esc closes.",
                panel_x + 18.0,
                panel_y + panel_h - 16.0,
                21.0,
                YELLOW,
            );
        }

        draw_text("NPC Agent", screen_w - 210.0, 34.0, 30.0, NPC_ACCENT);

        next_frame().await;
    }
}
