use polars::prelude::*;
use std::io;
use thousands::Separable;
//use std::{thread, time::Duration};

fn cls(){
    clearscreen::clear().expect("Gagal membersihkan layar");
}

fn main() {
    cls();

    let total_harga: u32 = 0;
    let total_admin: u32 = 0;
    let total_total: u32 = 0;
    let mut mode: u8;

    loop {
        cls();
        println!("PILIH MODE KALKULATOR");
        println!("1. Topup Dana");
        println!("2. Tarik Dana");
        println!("3. Tutup Kalkulator");
        println!("-----------------------");

        let mut input = String::new();

        if io::stdin().read_line(&mut input).is_err(){
            println!("Angka tidak valid.");
            continue;
        }

        mode = input.trim().parse().expect("Angka tidak valid.");

        if mode == 1 { let _ = topup(total_harga, total_admin, total_total);}
        else if mode == 2 {let _ = narik(total_harga, total_admin, total_total);}
        else if mode == 3 {cls(); break;}
    }
}

fn topup(mut total_harga: u32, mut total_admin: u32, mut total_total: u32) -> PolarsResult<()> {
    cls();
    let mut df1: DataFrame = df!(
        "No" => &[] as &[i8],
        "Harga" => &[] as &[String],
        "Admin" => &[] as &[String],
        "Total" => &[] as &[String]
    )
    .unwrap();

    let mut harga: u32;
    let mut admin: u16;
    let mut total: u32;
    let mut nomor: i8;

    nomor = 1;

    loop {
        
        println!("MASUKAN NOMINAL PEMBELIAN >> ");
        
        let mut input = String::new();
        
        if io::stdin().read_line(&mut input).is_err(){
            println!("Angka tidak valid.");
            continue;
        }

        harga = input.trim().parse().expect("Angka tidak valid.");
        
        if harga < 100000 && harga > 0 {
            admin = 3000
        } else if harga >= 100000 && harga < 1000000 {
            admin = 5000
        } else if harga >= 1000000 {
            admin = 10000
        } else {
            break Ok(());
        }

        total = harga + admin as u32;

        let newdf: DataFrame = df!(
            "No" => &[nomor] as &[i8],
            "Harga" => &[harga.separate_with_dots()] as &[String],
            "Admin" => &[admin.separate_with_dots()] as &[String],
            "Total" => &[total.separate_with_dots()] as &[String]
        )?;

        df1.vstack_mut(&newdf)?;

        total_harga = total_harga + harga;
        total_admin = total_admin + admin as u32;
        total_total = total_total + total;

        nomor = nomor + 1;
        cls();
        println!("{df1}");
        println!();
        println!("TOTAL PENGELUARAN : {}", total_harga.separate_with_dots());
        println!("TOTAL PENDAPATAN  : {}", total_total.separate_with_dots());
        println!("TOTAL PROFIT  : {}", total_admin.separate_with_dots());
        println!();
    }
}

fn narik(mut total_harga: u32, mut total_admin: u32, mut total_total: u32) -> PolarsResult<()> {
    cls();
    let mut df1: DataFrame = df!(
        "No" => &[] as &[i8],
        "Uang Masuk" => &[] as &[String],
        "Admin" => &[] as &[String],
        "Uang Keluar" => &[] as &[String]
    )
    .unwrap();

    let mut harga: u32;
    let mut admin: u16;
    let mut total: u32;
    let mut nomor: i8;

    nomor = 1;

    loop {
        
        println!("MASUKAN NOMINAL PENARIKAN >> ");
        
        let mut input = String::new();
        
        if io::stdin().read_line(&mut input).is_err(){
            println!("Angka tidak valid.");
            continue;
        }

        harga = input.trim().parse().expect("Angka tidak valid.");
        
        if harga < 100000 && harga > 0 {
            admin = 3000
        } else if harga >= 100000 && harga < 1000000 {
            admin = 5000
        } else if harga >= 1000000 {
            admin = 10000
        } else {
            break Ok(());
        }

        total = harga - admin as u32;

        let newdf: DataFrame = df!(
            "No" => &[nomor] as &[i8],
            "Uang Masuk" => &[harga.separate_with_dots()] as &[String],
            "Admin" => &[admin.separate_with_dots()] as &[String],
            "Uang Keluar" => &[total.separate_with_dots()] as &[String]
        )?;

        df1.vstack_mut(&newdf)?;

        total_harga = total_harga + harga;
        total_admin = total_admin + admin as u32;
        total_total = total_total + total;

        nomor = nomor + 1;
        cls();
        println!("{df1}");
        println!();
        println!("TOTAL PENDAPATAN  : {}", total_harga.separate_with_dots());
        println!("TOTAL PENGELUARAN : {}", total_total.separate_with_dots());
        println!("TOTAL PROFIT  : {}", total_admin.separate_with_dots());
        println!();
    }
}