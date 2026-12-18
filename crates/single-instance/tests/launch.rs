//! Real processes: the test binary starts copies of itself that act as launches of one program.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant};

use waraq_single_instance::{Launch, claim, position_of};

/// A launch. Does nothing in a normal test run.
#[test]
fn launch() {
    let Ok(app) = std::env::var("SI_APP") else { return };
    let result = PathBuf::from(std::env::var("SI_RESULT").unwrap());
    let files = vec![PathBuf::from(std::env::var("SI_FILE").unwrap())];
    let hung = std::env::var("SI_HUNG").is_ok();
    let text = match claim(&app, &files) {
        Launch::Forwarded => "forwarded".to_owned(),
        Launch::Alone => "alone".to_owned(),
        Launch::Primary(instance) => {
            let mut open = files;
            // A slow start, so the other launches arrive before the first poll.
            sleep(Duration::from_millis(600));
            if hung {
                instance.poll();
                std::fs::write(result.with_extension("ready"), "").unwrap();
                sleep(Duration::from_secs(8));
            } else {
                let end = Instant::now() + Duration::from_secs(5);
                while Instant::now() < end {
                    for files in instance.poll() {
                        for file in files {
                            if position_of(open.iter(), &file).is_none() {
                                open.push(file);
                            }
                        }
                    }
                    sleep(Duration::from_millis(20));
                }
            }
            format!("primary {}", open.len())
        }
    };
    std::fs::write(result, text).unwrap();
}

fn start(app: &str, file: &Path, result: &Path, hung: bool) -> Child {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["launch", "--exact"]).env("SI_APP", app).env("SI_FILE", file).env("SI_RESULT", result);
    if hung {
        command.env("SI_HUNG", "1");
    }
    command.spawn().unwrap()
}

fn scene(name: &str) -> (String, PathBuf) {
    let app = format!("test-{name}-{}", std::process::id());
    let dir = std::env::temp_dir().join(&app);
    std::fs::create_dir_all(&dir).unwrap();
    (app, dir)
}

fn three_at_once(name: &str, files: [&str; 3]) -> Vec<String> {
    let (app, dir) = scene(name);
    let results: Vec<PathBuf> = (0..3).map(|at| dir.join(format!("result-{at}"))).collect();
    let children: Vec<Child> = files
        .iter()
        .zip(&results)
        .map(|(file, result)| {
            let file = dir.join(file);
            std::fs::write(&file, "x").unwrap();
            start(&app, &file, result, false)
        })
        .collect();
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    let mut got: Vec<String> = results.iter().map(|result| std::fs::read_to_string(result).unwrap()).collect();
    got.sort();
    got
}

#[test]
fn the_same_file_three_times_is_one_process_and_one_document() {
    assert_eq!(three_at_once("same", ["a.txt", "a.txt", "a.txt"]), ["forwarded", "forwarded", "primary 1"]);
}

#[test]
fn three_files_are_one_process_and_three_documents() {
    assert_eq!(three_at_once("different", ["a.txt", "b.txt", "c.txt"]), ["forwarded", "forwarded", "primary 3"]);
}

#[test]
fn a_hung_first_instance_does_not_swallow_the_file() {
    let (app, dir) = scene("hung");
    let file = dir.join("a.txt");
    std::fs::write(&file, "x").unwrap();
    let (first, second) = (dir.join("first"), dir.join("second"));
    let mut hung = start(&app, &file, &first, true);
    let end = Instant::now() + Duration::from_secs(10);
    while !first.with_extension("ready").exists() {
        assert!(Instant::now() < end, "the first instance did not start");
        sleep(Duration::from_millis(20));
    }
    let asked = Instant::now();
    assert!(start(&app, &file, &second, false).wait().unwrap().success());
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "alone");
    assert!(asked.elapsed() < Duration::from_secs(6));
    assert!(hung.wait().unwrap().success());
}

#[cfg(windows)]
#[test]
fn case_and_relative_parts_name_one_file() {
    let (_, dir) = scene("names");
    let file = dir.join("Report.txt");
    std::fs::write(&file, "x").unwrap();
    let other = dir.join(".").join("REPORT.TXT");
    assert_eq!(position_of([&file], &other), Some(0));
}
