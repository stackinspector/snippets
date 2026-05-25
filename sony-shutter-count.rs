#[repr(u8)]
enum Series {
    DSLR = 240,
    DSL5 = 241,
    DSLT = 242,
    ILC1 = 243,
    ILC2 = 244,
    ILC3 = 245,
}

static MODELS: phf::Map<&'static str, Series> = phf::phf_map! {
    "DSLR-A230" => Series::DSLR,
    "DSLR-A290" => Series::DSLR,
    "DSLR-A330" => Series::DSLR,
    "DSLR-A380" => Series::DSLR,
    "DSLR-A390" => Series::DSLR,
    "DSLR-A450" => Series::DSL5,
    "DSLR-A500" => Series::DSL5,
    "DSLR-A550" => Series::DSL5,
    "DSLR-A560" => Series::DSLT,
    "DSLR-A580" => Series::DSLT,
    "DSLR-A850" => Series::DSLR,
    "DSLR-A900" => Series::DSLR,
    "NEX-3" => Series::DSLT,
    "NEX-C3" => Series::DSLT,
    "NEX-F3" => Series::ILC1,
    "NEX-3N" => Series::ILC1,
    "NEX-5" => Series::DSLT,
    "NEX-5N" => Series::ILC1,
    "NEX-5R" => Series::ILC1,
    "NEX-5T" => Series::ILC1,
    "NEX-6" => Series::ILC1,
    "NEX-7" => Series::ILC1,
    "SLT-A33" => Series::DSLT,
    "SLT-A35" => Series::DSLT,
    "SLT-A37" => Series::ILC1,
    "SLT-A55" => Series::DSLT,
    "SLT-A55V" => Series::DSLT,
    "SLT-A57" => Series::ILC1,
    "SLT-A58" => Series::ILC1,
    "SLT-A65" => Series::ILC1,
    "SLT-A65V" => Series::ILC1,
    "ILCA-68" => Series::ILC1,
    "SLT-A77" => Series::ILC1,
    "SLT-A77V" => Series::ILC1,
    "ILCA-77M2" => Series::ILC1,
    "SLT-A99" => Series::ILC1,
    "SLT-A99V" => Series::ILC1,
    "ILCA-99M2" => Series::ILC1,
    "ILCE-3000" => Series::ILC1,
    "ILCE-3500" => Series::ILC1,
    "ILCE-5000" => Series::ILC1,
    "ILCE-5100" => Series::ILC1,
    "ILCE-6000" => Series::ILC1,
    "ILCE-6001" => Series::ILC1,
    "ILCE-6100" => Series::ILC2,
    "ILCE-6300" => Series::ILC2,
    "ILCE-6400" => Series::ILC2,
    "ILCE-6500" => Series::ILC2,
    "ILCE-6600" => Series::ILC2,
    "ILCE-6700" => Series::ILC3,
    "ILCE-7C" => Series::ILC2,
    "ILCE-7CM2" => Series::ILC3,
    "ILCE-7CR" => Series::ILC3,
    "ILCE-7" => Series::ILC1,
    "ILCE-7M2" => Series::ILC1,
    "ILCE-7M3" => Series::ILC2,
    "ILCE-7M4" => Series::ILC2,
    "ILCE-7M4A" => Series::ILC2,
    "ILCE-7R" => Series::ILC1,
    "ILCE-7RM2" => Series::ILC2,
    "ILCE-7RM3" => Series::ILC2,
    "ILCE-7RM3A" => Series::ILC2,
    "ILCE-7RM4" => Series::ILC2,
    "ILCE-7RM4A" => Series::ILC2,
    "ILCE-7RM5" => Series::ILC2,
    "ILCE-7S" => Series::ILC1,
    "ILCE-7SM2" => Series::ILC2,
    "ILCE-7SM3" => Series::ILC2,
    "ILCE-9" => Series::ILC2,
    "ILCE-9M2" => Series::ILC2,
    "ILCE-1" => Series::ILC2,
};

const fn gen_decipher_table() -> [u8; 256] {
    let mut decipher_table = [0; 256];
    // TODO(Rust): cannot use `for` loop on `std::ops::Range<u8>` in constant functions
    let mut i: u32 = 0;
    while i < 256 {
        decipher_table[i as usize] = if i < 249 {
            (i * i * i) % 249
        } else {
            i
        } as u8;
        i += 1;
    }
    decipher_table
}

static DECIPHER_TABLE: [u8; 256] = gen_decipher_table();

fn gen_inverse_decipher_table(decipher_table: &[u8; 256]) -> [u8; 256] {
    let mut inverse_decipher_table_with_opt = [None; 256];
    // TODO(Rust): cannot use `for` loop on `std::ops::Range<u8>` in constant functions
    let mut i = 0;
    while i < 256 {
        let value = decipher_table[i] as usize;
        let slot = &mut inverse_decipher_table_with_opt[value];
        if slot.is_none() {
            *slot = Some(i as u8);
        } else {
            unreachable!();
        }
        i += 1;
    }

    // TODO(Rust): `array::<impl [T; N]>::map` is not yet stable as a const fn
    // TODO(Rust): cannot use `for` loop on `std::ops::Range<u8>` in constant functions
    i = 0;
    while i < 256 {

        i += 1;
    }
    inverse_decipher_table_with_opt.map(|n| n.unwrap())
}


fn main() {
    dbg!(gen_inverse_decipher_table(&DECIPHER_TABLE));
}
