use std::{io::BufRead, path::PathBuf};

fn main() {
    let mut args = std::env::args_os();
    let _ = args.next();
    let list_file = std::fs::File::open(args.next().unwrap()).unwrap();
    let dest_dir: PathBuf = args.next().unwrap().into();
    let list_iter = std::io::BufReader::new(list_file).lines();
    for name in list_iter {
        let name = name.unwrap();
        let mut name_iter = name.split(" ");
        let orig = name_iter.next().unwrap();
        if name_iter.next().is_some() {
            let orig_fullname = dest_dir.join(format!("{}.mp4", orig));
            let dest_fullname = dest_dir.join(format!("{}.mp4", name));
            std::fs::rename(orig_fullname, dest_fullname).unwrap()
        }
    }
}
