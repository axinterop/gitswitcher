mod utils;

use std::{
    cmp::max,
    io::{Write, stdin, stdout},
    path::{Path, PathBuf},
    process::Command,
};

use serde::Deserialize;

use crate::utils::digits_num;

const PROFILES_FILENAME: &str = "profiles.toml";

#[derive(Deserialize)]
struct ProfileFile {
    profiles: Vec<Profile>,
}

#[derive(Deserialize)]
pub struct Profile {
    name: String,
    email: String,
    signkey: Option<PathBuf>,
    description: Option<String>,
}

fn main() {
    let cwd = get_current_working_directory();
    if !is_git_repository(&cwd) {
        eprintln!("Not git repo.");
        return;
    }

    let profiles = load_profiles();
    print_profiles(&profiles);
    let index = prompt_profile_index(profiles.len());
    apply_profile(&profiles[index]);
}

fn load_profiles() -> Vec<Profile> {
    let config_dir = dirs::config_local_dir().expect("local config dir should be able to load");
    let crate_name = env!("CARGO_PKG_NAME");
    let gitswitcher_dir = config_dir.join(crate_name);
    let profiles_file = gitswitcher_dir.join(PROFILES_FILENAME);

    if !profiles_file.exists() {
        std::fs::File::create(&profiles_file).expect("could not be able to create profile file");
    }

    let profiles_content =
        std::fs::read_to_string(profiles_file).expect("profiles file should be readable");
    let toml_result: ProfileFile =
        toml::from_str(&profiles_content).expect("profiles file content should be parseable");
    toml_result.profiles
}

fn print_profiles(profiles: &[Profile]) {
    assert!(profiles.len() != 0);

    // prepare printing data
    struct PrintHeaders<'a> {
        index: &'a str,
        name: &'a str,
        email: &'a str,
        description: &'a str,
        signkey: &'a str,
    }
    // TODO: Make it global or put in some config file.
    let headers = PrintHeaders {
        index: " ",
        name: "Name",
        email: "Email",
        description: "Description",
        signkey: "Signkey",
    };
    let description_none_placeholder = "-";
    let signkey_none_placeholder = "-";

    let char_gap = " ";
    let size_gap = 3;

    // calculate printing offsets
    let offset_index: usize = max(
        headers.index.len(),
        digits_num(profiles.len() as i32) as usize,
    );
    let mut offset_name = headers.name.len();
    let mut offset_email = headers.email.len();
    let mut offset_description = max(
        headers.description.len(),
        description_none_placeholder.len(),
    );
    // TODO: Implement limit for offset in addition to signkey path string truncation.
    let mut offset_signkey = max(headers.signkey.len(), signkey_none_placeholder.len());

    for profile in profiles {
        offset_name = max(profile.name.len(), offset_name);
        offset_email = max(profile.email.len(), offset_email);
        if profile.description.is_some() {
            offset_description = max(
                profile.description.as_ref().unwrap().len(),
                offset_description,
            );
        }
        if profile.signkey.is_some() {
            offset_signkey = max(
                profile
                    .signkey
                    .as_ref()
                    .unwrap()
                    .to_string_lossy()
                    .to_string()
                    .len(),
                offset_signkey,
            );
        }
    }

    // print headers with offsets
    println!(
        "{:offset_index$}{char_gap:size_gap$}{:offset_name$}{char_gap:size_gap$}{:offset_email$}{char_gap:size_gap$}{:offset_description$}{char_gap:size_gap$}{:offset_signkey$}",
        headers.index, headers.name, headers.email, headers.description, headers.signkey
    );

    // print profiles with offsets
    for (index, profile) in profiles.iter().enumerate() {
        println!(
            "{:offset_index$}{char_gap:size_gap$}{:offset_name$}{char_gap:size_gap$}{:offset_email$}{char_gap:size_gap$}{:offset_description$}{char_gap:size_gap$}{:offset_signkey$}",
            index + 1,
            profile.name,
            profile.email,
            match &profile.description {
                Some(desc) => desc.clone(),
                None => description_none_placeholder.to_string(),
            },
            match &profile.signkey {
                // TODO: Implement truncation from left for signkey path. It should be something like ".../last_folder/filename.pub".
                Some(signkey) => signkey.to_string_lossy().to_string(),
                None => signkey_none_placeholder.to_string(),
            },
        )
    }
}

fn prompt_profile_index(profiles_num: usize) -> usize {
    assert!(profiles_num > 0);

    let mut input = String::new();
    let profile_index = loop {
        // print interactive message
        match profiles_num {
            1 => {
                print!("Choose profile [1]: ")
            }
            _ => {
                print!("Choose profile [1-{}]: ", profiles_num)
            }
        };
        stdout().flush().expect("stdout should be flushed");

        // request input
        input.clear();
        stdin()
            .read_line(&mut input)
            .expect("stdin should read line");

        // parse input
        let parsed_choice = match input.trim().parse::<usize>() {
            Ok(value) => value,
            Err(_) => {
                println!("Invalid input. Try again.");
                continue;
            }
        };
        // TODO: Implement 'n' option for new profile.
        // TODO: Implement 'd' option for profile deletion.
        // TODO: Implement return of command.

        let profile_index = parsed_choice - 1;

        // validate input
        if profile_index >= profiles_num {
            println!("Choice is out of bound. Try again.");
            continue;
        }

        break profile_index;
    };

    // return actual index
    assert!(profile_index < profiles_num);
    profile_index
}

fn apply_profile(profile: &Profile) {
    let cwd = get_current_working_directory();

    let set_name_command = Command::new("git")
        .args(["config", "user.name"])
        .arg(profile.name.clone())
        .current_dir(&cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(set_name_command.success());

    let set_email_command = Command::new("git")
        .args(["config", "user.email"])
        .arg(profile.email.clone())
        .current_dir(&cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(set_email_command.success());

    // TODO: Prompt to create key if is absent does not exist
    if profile.signkey.is_none() {
        // TODO: If signkey is none, but also gpg.format (may not), commit.gpgsign and tag.gpgsign are set to true
        // TODO: - unset those.
        return;
    }

    let signkey = profile.signkey.as_ref().unwrap();

    let set_signingkey_command = Command::new("git")
        .args(["config", "user.signingkey"])
        .arg(signkey.to_string_lossy().to_string())
        .current_dir(&cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(set_signingkey_command.success());

    let set_gpg_format_command = Command::new("git")
        .args(["config", "gpg.format"])
        .arg("ssh")
        .current_dir(&cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(set_gpg_format_command.success());

    let set_commit_gpgsign_command = Command::new("git")
        .args(["config", "commit.gpgsign"])
        .arg("true")
        .current_dir(&cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(set_commit_gpgsign_command.success());

    let set_tag_gpgsign_command = Command::new("git")
        .args(["config", "tag.gpgsign"])
        .arg("true")
        .current_dir(&cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(set_tag_gpgsign_command.success());
}

fn get_current_working_directory() -> PathBuf {
    std::env::current_dir().expect("current dir should be accessible from the env")
}

pub fn is_git_repository(path: &Path) -> bool {
    let status = Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match status {
        Ok(exit_status) if exit_status.success() => {
            return true;
        }
        Ok(_) => {
            return false;
        }
        Err(err) => {
            panic!("could not check if path is git repository: {err}")
        }
    }
}
