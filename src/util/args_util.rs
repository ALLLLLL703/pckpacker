use std::{borrow::Cow, fs, string};

use log::{error, warn};

#[derive(Debug)]
pub struct Opts {
    pub verbose: bool,
    pub output: Option<String>,
    pub positional: Vec<String>,
    pub action: Vec<CmdAction>,
    pub help: bool,
    pub pack_dir: Option<String>,
    pub pck_version: u32,
    pub godot_version: GodotVersion,
}

#[derive(Default, Debug)]
pub struct GodotVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            verbose: Default::default(),
            output: Some(String::from("./out.pck")),
            positional: Default::default(),
            action: Default::default(),
            help: Default::default(),
            pack_dir: Some(".".to_string()),
            pck_version: 3,
            godot_version: GodotVersion {
                major: 4,
                minor: 5,
                patch: 1,
            },
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum CmdAction {
    Extract,
    AddPack,
    Verbose,
    #[default]
    CreatePack,
    List,
}

///obviously pasing the args
///See [CmdAction] [Opts]
//
pub fn parse_args(raw: &[String]) -> Opts {
    let mut opts = Opts::default();
    let mut iter = raw.iter();
    if let Some(arg) = iter.next() {
        if arg.as_str() == "--help" || arg.as_str() == "-h" {
            opts.help = true;
            return opts;
        }
        opts.action = parse_action(arg);
        if opts.action.contains(&CmdAction::Verbose) {
            opts.verbose = true;
        }
    }
    let mut has_dir = false;
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--output" | "-o" => {
                opts.output = iter.next().cloned();
            }
            s if s.starts_with("--output=") => {
                let temp_path = &s["--output=".len()..];
                opts.output = Some(
                    shellexpand::full(temp_path)
                        .unwrap_or_else(|_| {
                            error!("Error on resolve path{}, using default", temp_path);
                            "./out.pck".into()
                        })
                        .to_string(),
                );
            }
            "--verbose" => opts.verbose = true,
            "--version" | "-v" => {
                if let Some(s) = iter.next().cloned() {
                    if let Ok(i) = s.parse::<u32>() {
                        if i >= 1 && i <= 3 {
                            opts.pck_version = i;
                        } else {
                            error!("input a invalid pck version `{}`, using default", i);
                        }
                    } else {
                        error!(
                            "failed on parse int `{}` on getting the version of pck, using default",
                            s
                        )
                    }
                } else {
                    error!("plz type a version after option -v | --version");
                }
            }
            "--godot-version" | "-gv" => {
                if let Some(s) = iter.next().cloned() {
                    let splits = s.split('.');
                    let split_vec = splits.clone().collect::<Vec<&str>>();
                    if split_vec.len() < 1 || split_vec.len() > 3 {
                        error!("plz typing a valid version number");
                    }
                    let mut i: u32 = 0;
                    for version_str in splits {
                        if let Ok(integer) = version_str.parse::<u32>() {
                            match i {
                                0 => opts.godot_version.major = integer,
                                1 => opts.godot_version.minor = integer,
                                2 => opts.godot_version.patch = integer,
                                _ => {
                                    warn!(
                                        "there is no need to have so many `.` in godot version options"
                                    );
                                    break;
                                }
                            }
                            i += 1;
                        } else {
                            error!("Error on parsing godot version `{}` ,using default", s);
                        }
                    }
                }
            }
            s if !has_dir => {
                opts.pack_dir = Some(
                    shellexpand::full(s)
                        .unwrap_or_else(|_| panic!("error on resolve input dir"))
                        .to_string(),
                );
                has_dir = true;
            }

            _ => {}
        }
    }
    if let Some(pack_dir) = opts.pack_dir.clone()
        && let Ok(ok) = fs::canonicalize(pack_dir)
    {
        opts.pack_dir = Some(ok.to_string_lossy().to_string());
    }
    if let Some(output_dir) = opts.output.clone()
        && let Ok(ok) = fs::canonicalize(output_dir)
    {
        opts.output = Some(ok.to_string_lossy().to_string());
    }

    opts
}

pub fn parse_action(raw: &String) -> Vec<CmdAction> {
    let mut actions = vec![];

    let iter = raw.chars();
    for arg in iter {
        match arg {
            'a' => {
                if actions.contains(&CmdAction::Extract) {
                    panic!("Extract and Add should not put in one process!");
                }
                actions.push(CmdAction::AddPack);
            }
            'e' => {
                if actions.contains(&CmdAction::AddPack) || actions.contains(&CmdAction::CreatePack)
                {
                    panic!("Extract and Add or Extract and Create should not put in one process!");
                }
                actions.push(CmdAction::Extract);
            }
            'v' => {
                actions.push(CmdAction::Verbose);
            }
            'c' => {
                if actions.contains(&CmdAction::Extract) {
                    panic!("Extract and Add or Extract and Create should not put in one process!");
                }
                actions.push(CmdAction::CreatePack);
            }
            'l' => {
                if actions.contains(&CmdAction::AddPack) && actions.contains(&CmdAction::CreatePack)
                {
                    panic!("List should not be typed with addpack and createpack");
                }
                actions.push(CmdAction::List);
            }

            _ => {
                panic!("plz give an action")
            }
        }
    }
    actions
}
