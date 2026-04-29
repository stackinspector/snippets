fn cmp_entries<'a>(mut tar_entry: tar::Entry<'a, std::fs::File>, mut fs_entry: std::fs::File) -> bool {
    const BUF_LEN: usize = 8 * 1024;
    let mut tar_buf = [0; BUF_LEN];
    let mut fs_buf = [0; BUF_LEN];

    loop {
        use std::io::Read;
        let tar_rest = tar_entry.read(&mut tar_buf).unwrap();
        let fs_rest = fs_entry.read(&mut fs_buf).unwrap();

        if tar_rest != fs_rest {
            return false;
        }

        if tar_rest == 0 {
            break;
        }

        if tar_buf[..tar_rest] != fs_buf[..fs_rest] {
            return false;
        }
    }

    true
}

fn main() {
    let mut args = std::env::args_os();
    let _ = args.next().unwrap();
    let tar_file = args.next().unwrap();
    let fs_base_path: std::path::PathBuf = args.next().unwrap().into();

    let tar_file = std::fs::OpenOptions::new().read(true).open(tar_file).unwrap();
    let mut tar_file = tar::Archive::new(tar_file);
    let tar_entries = tar_file.entries().unwrap();

    for tar_entry in tar_entries {
        let tar_entry = tar_entry.unwrap();
        use tar::EntryType::*;
        match tar_entry.header().entry_type() {
            Directory => continue,
            Regular | Continuous | GNUSparse => {}
            _ => panic!(),
        }
        let tar_entry_path = tar_entry.path().unwrap().to_path_buf();

        let fs_entry_path = fs_base_path.join(&tar_entry_path);
        let fs_entry = std::fs::OpenOptions::new().read(true).open(&fs_entry_path).unwrap();

        if cmp_entries(tar_entry, fs_entry) {
            std::fs::remove_file(&fs_entry_path).unwrap();
        } else {
            println!("{:?} {:?}", tar_entry_path, fs_entry_path);
        }
    }
}
