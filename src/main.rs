use std::io::{self, Write};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    loop {
        println!("\n=== Rust Timer & Stopwatch ===");
        println!("1. Timer");
        println!("2. Stopwatch");
        println!("3. Exit");
        
        let choice = get_input("Select an option (1-3): ");

        match choice.as_str() {
            "1" => run_timer(),
            "2" => run_stopwatch(),
            "3" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, please try again."),
        }
    }
}

// --- TIMER LOGIC ---
fn run_timer() {
    println!("\n--- Set Timer ---");
    let hours: u64 = get_input("Hours: ").parse().unwrap_or(0);
    let minutes: u64 = get_input("Minutes: ").parse().unwrap_or(0);
    let seconds: u64 = get_input("Seconds: ").parse().unwrap_or(0);

    let total_duration = Duration::from_secs((hours * 3600) + (minutes * 60) + seconds);

    if total_duration.as_secs() == 0 {
        println!("Timer duration must be greater than 0.");
        return;
    }

    let start = Instant::now();
    println!("Timer started! (Press Ctrl+C to force quit)");

    while start.elapsed() < total_duration {
        let remaining = total_duration - start.elapsed();
        
        // Print with carriage return (\r) to overwrite the current line
        print!("\rTime remaining: {:02}:{:02}:{:02}  ",
            remaining.as_secs() / 3600,
            (remaining.as_secs() / 60) % 60,
            remaining.as_secs() % 60
        );
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(100)); // Sleep briefly to prevent high CPU usage
    }

    println!("\n\x07Time's up!"); // \x07 is the ASCII bell character (might beep depending on terminal)
}

// --- STOPWATCH LOGIC ---
fn run_stopwatch() {
    println!("\n--- Stopwatch ---");
    println!("Press [ENTER] to record a lap.");
    println!("Type 'q' and press [ENTER] to quit.");
    
    let start = Instant::now();
    let mut last_lap = start;
    let mut lap_count = 1;

    // Use a channel to communicate between the input thread and the main clock loop
    let (tx, rx) = mpsc::channel();

    // Spawn a background thread to wait for user input without blocking the clock
    thread::spawn(move || {
        loop {
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            
            if input.trim() == "q" {
                tx.send("quit").unwrap();
                break;
            } else {
                tx.send("lap").unwrap();
            }
        }
    });

    loop {
        // Check if the input thread sent any messages
        if let Ok(msg) = rx.try_recv() {
            if msg == "quit" {
                break;
            } else if msg == "lap" {
                let now = Instant::now();
                let total_elapsed = now.duration_since(start);
                let lap_elapsed = now.duration_since(last_lap);
                
                println!("\nLap {}: Total: {:02}:{:02}:{:02}.{:03} | Lap Time: {:02}:{:02}:{:02}.{:03}", 
                    lap_count,
                    total_elapsed.as_secs() / 3600, (total_elapsed.as_secs() / 60) % 60, total_elapsed.as_secs() % 60, total_elapsed.subsec_millis(),
                    lap_elapsed.as_secs() / 3600, (lap_elapsed.as_secs() / 60) % 60, lap_elapsed.as_secs() % 60, lap_elapsed.subsec_millis()
                );
                
                lap_count += 1;
                last_lap = now;
            }
        }

        // Continually update the running clock
        let elapsed = start.elapsed();
        print!("\rElapsed: {:02}:{:02}:{:02}.{:03}  ",
            elapsed.as_secs() / 3600,
            (elapsed.as_secs() / 60) % 60,
            elapsed.as_secs() % 60,
            elapsed.subsec_millis()
        );
        io::stdout().flush().unwrap();
        
        // Refresh rate of the clock (~20 FPS)
        thread::sleep(Duration::from_millis(50));
    }
    
    let final_time = start.elapsed();
    println!("\nStopwatch stopped at {:02}:{:02}:{:02}.{:03}", 
        final_time.as_secs() / 3600, (final_time.as_secs() / 60) % 60, final_time.as_secs() % 60, final_time.subsec_millis()
    );
}

// --- HELPER FUNCTION ---
fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap(); // Ensure the prompt prints before waiting for input
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}