struct FlagDef {
    short: Option<char>,
    long: &'static str,
    arg: Option<&'static str>,
    desc: &'static str,
}

struct ActionDef {
    name: &'static str,
    short: char,
    desc: &'static str,
}
const COMMANDS: &[ActionDef] = &[
    ActionDef {
        name: "extract",
        short: 'e',
        desc: "extract all files from a .pck",
    },
    ActionDef {
        name: "pack",
        short: 'c',
        desc: "create a new .pck from a directory",
    },
    ActionDef {
        name: "add",
        short: 'a',
        desc: "add files into an existing .pck",
    },
    ActionDef {
        name: "list",
        short: 'l',
        desc: "list contents of a .pck",
    },
];
const FLAGS: &[FlagDef] = &[
    FlagDef {
        short: Some('v'),
        long: "--verbose",
        arg: None,
        desc: "enable verbose output",
    },
    FlagDef {
        short: Some('o'),
        long: "--output",
        arg: Some("PATH"),
        desc: "output file path (default: ./out.pck)",
    },
    FlagDef {
        short: Some('h'),
        long: "--help",
        arg: None,
        desc: "show this help message",
    },
];
pub fn print_help() {
    println!("Usage: pckpacker <ACTION> [OPTIONS] [PATH]");
    println!();
    println!("Actions (combine as flags, e.g. -ev for extract+verbose):");
    for cmd in COMMANDS {
        println!("  {:<2}  {:<12}  {}", cmd.short, cmd.name, cmd.desc);
    }
    println!();
    println!("Options:");
    for flag in FLAGS {
        let short = flag
            .short
            .map(|c| format!("-{}", c))
            .unwrap_or_else(|| "  ".to_string());
        let arg_hint = flag.arg.map(|a| format!(" <{}>", a)).unwrap_or_default();
        println!("  {}, {}{:<20}  {}", short, flag.long, arg_hint, flag.desc);
    }
    println!();
    println!("Examples:");
    println!("  pckpacker e game.pck ./output/");
    println!("  pckpacker c ./assets/ -o game.pck");
    println!("  pckpacker l game.pck");
}
