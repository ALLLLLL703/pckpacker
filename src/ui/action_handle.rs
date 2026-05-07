use std::{
    fs::{File, OpenOptions},
    io::BufWriter,
    path::Path,
};

use log::{error, info};

use crate::{
    pck::{
        header::PckHeader,
        read::{extract, list_with_out_header},
        write::{self, create_pck, write_data_in_v2_plus},
    },
    util::args_util::{CmdAction, Opts},
};

pub fn handle_args(args: &Opts) {
    if args.action.contains(&CmdAction::List) {
        let mut result_header = PckHeader::default();
        if let Some(path) = args.pack_dir.clone() {
            let result =
                list_with_out_header(Path::new(path.as_str()), &mut result_header).unwrap();

            for i in result {
                println!("{} size: {} offset: {}", i.path, i.size, i.offset);
            }
        } else {
            error!("should give a pck file to list actions!");
            panic!();
        }
    }
    if args.action.contains(&CmdAction::Extract) {
        if let Some(source) = &args.pack_dir
            && let Some(dest) = &args.output
        {
            let source_path = Path::new(source);
            let dest_path = Path::new(dest);

            if let Err(e) = extract(source_path, dest_path) {
                error!(
                    "maybe something wrong with the file:{}",
                    source_path.as_os_str().to_string_lossy()
                );
                panic!();
            }
        } else {
            error!("source or output file not provided");
            panic!()
        }
    }

    if args.action.contains(&CmdAction::CreatePack) {
        let output_path_string = args.output.clone().unwrap_or("./out.pck".to_string());
        let output_path = Path::new(output_path_string.as_str());
        if let Err(err) = create_pck(output_path, args) {
            error!("{err}");
        } else {
            info!("Successfully create pck!");
        }
    }
}
