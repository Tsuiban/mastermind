// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use clap::Parser;
use itertools::Itertools;
use slint::{quit_event_loop, Model, ModelRc, SharedString, VecModel};
use std::error::Error;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let ui = AppWindow::new()?;

    let fields = vec![SharedString::default(); if args.expert { args.n + 1 } else { args.n-1 }];
    ui.set_bins(ModelRc::new(VecModel::from(fields)));

    let secret = (0..args.n).map(|_| rand::random_range(1..=9)).collect_vec();
    ui.set_secret(ModelRc::new(VecModel::from(secret)));

    ui.on_process_guess({
        let ui_weak = ui.as_weak();
        let n = args.n;
        let mut turn_count = 0;
        move |first_guess, remaining_guesses| {
            let ui = ui_weak.unwrap();

            let blank_guess = SharedString::default();

            let secret = ui.get_secret().iter().map((|v| v as u8).to_owned()).collect_vec();

            let guesses_blank_count = remaining_guesses.iter().filter(|v| *v == blank_guess).count();
            if first_guess == blank_guess || guesses_blank_count > 0 {
                return;
            }

            let row = classify(secret, first_guess, remaining_guesses);
            let row = ModelRc::new(VecModel::from(row));

            let history_rows = ui.get_history();
            let history_vecmodel = history_rows.as_any().downcast_ref::<VecModel<ModelRc<HistoryCell>>>().unwrap();

            if row.iter().filter(|v| v.cell_state == CellState::Correct).count() == n {
                ui.set_game_state(GameState::Won);
                turn_count = 0;
                ui.set_win_count(ui.get_win_count() + 1);
            } else {
                turn_count += 1;
                if turn_count >= args.turns {
                    ui.set_game_state(GameState::Lost);
                    ui.set_lose_count(ui.get_lose_count() + 1);
                }
            }
            
            history_vecmodel.push(row);

            ui.set_history(ModelRc::new(history_rows));

        }
    });

    ui.on_play_again({
        let ui_weak = ui.as_weak();
        move || {
            let ui = ui_weak.unwrap();
            let secret = ModelRc::new(VecModel::from(ui.get_secret().iter().map(|_| rand::random_range(1..=9)).collect_vec()));
            ui.set_secret(secret);
            ModelRc::new(VecModel::from(vec![SharedString::default(); if args.expert { args.n + 1 } else { args.n-1 }]))
        }
    });

    ui.on_quit(move || { let _ = quit_event_loop(); });

    ui.run()?;

    Ok(())
}

const GUESS_USED : u8 = 10;
const SECRET_USED : u8 = 11;

fn classify(secret : Vec<u8>, first_guess: SharedString, remaining_guesses: ModelRc<SharedString>) -> Vec<HistoryCell> {
    let mut guesses = vec![first_guess];
    guesses.extend(remaining_guesses.iter());
    let mut guesses = guesses.iter().map(|v| v.parse::<u8>().unwrap()).collect_vec();
    let mut results = guesses.iter().map(|v| HistoryCell { value: v.clone() as i32, cell_state: CellState::Unused}).collect_vec();
    let mut secret = secret.clone();

    for index in 0..secret.len() {
        if secret[index] == guesses[index] {
            secret[index] = SECRET_USED;
            guesses[index] = GUESS_USED;
            results[index].cell_state = CellState::Correct;
        }
    }

    for index in 0..guesses.len() {
        if let Some(position) = secret.iter().position(|x| guesses[index] == *x) {
            secret[position] = SECRET_USED;
            guesses[index] = GUESS_USED;
            results[index].cell_state = CellState::Used;
        }
    }

    results
}

#[derive(Debug, Clone, Parser)]
#[clap(author, version, about, long_about = None)]
struct Args {
    #[clap(short='x', long)]
    expert : bool,

    #[clap(short, long, default_value_t = 5)]
    n : usize,

    #[clap(short, long, default_value_t = 10)]
    turns : usize,
}
