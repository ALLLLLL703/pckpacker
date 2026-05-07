use std::path::Path;

use crate::pck::{header::PckHeader, read::list_with_out_header, write};

pub fn test_list() {
    let path = Path::new(
        "/home/sanae/.local/share/Steam/steamapps/common/Slay the Spire 2/SlayTheSpire2.pck",
    );
    let mut result_header = PckHeader::default();
    let result = list_with_out_header(path, &mut result_header).unwrap();

    for i in result {
        println!("{} size: {} offset: {}", i.path, i.size, i.offset);
    }
}
