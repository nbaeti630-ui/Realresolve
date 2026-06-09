use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
enum Pilihan {
    Ya,
    Tidak,
}

struct Market {
    pertanyaan: String,
    pool_ya: u64,
    pool_tidak: u64,
    taruhan_ya: HashMap<String, u64>,
    taruhan_tidak: HashMap<String, u64>,
    selesai: bool,
}

impl Market {
    fn baru(pertanyaan: &str) -> Self {
        Market {
            pertanyaan: pertanyaan.to_string(),
            pool_ya: 0,
            pool_tidak: 0,
            taruhan_ya: HashMap::new(),
            taruhan_tidak: HashMap::new(),
            selesai: false,
        }
    }

    fn pasang_taruhan(&mut self, nama: &str, pilihan: Pilihan, jumlah: u64) {
        match pilihan {
            Pilihan::Ya => {
                self.pool_ya += jumlah;
                *self.taruhan_ya.entry(nama.to_string()).or_insert(0) += jumlah;
            }
            Pilihan::Tidak => {
                self.pool_tidak += jumlah;
                *self.taruhan_tidak.entry(nama.to_string()).or_insert(0) += jumlah;
            }
        }
        println!("  + {nama} taruhan {jumlah} koin ke {pilihan:?}");
    }

    fn resolve(&mut self, hasil_ya: bool) {
        if self.selesai {
            return;
        }
        let total = self.pool_ya + self.pool_tidak;
        println!("Hasil dunia nyata: {}", if hasil_ya { "YA (tuan rumah menang)" } else { "TIDAK" });
        println!("Total pool: {total} koin");

        let (pemenang, pool_menang) = if hasil_ya {
            (&self.taruhan_ya, self.pool_ya)
        } else {
            (&self.taruhan_tidak, self.pool_tidak)
        };

        if pool_menang == 0 {
            println!("Tidak ada pemenang. Dana dikembalikan.");
            self.selesai = true;
            return;
        }

        println!("Pembayaran otomatis ke pemenang:");
        for (nama, taruhan) in pemenang {
            let bayar = (*taruhan as u128 * total as u128 / pool_menang as u128) as u64;
            println!("  -> {nama}: {bayar} koin (dari taruhan {taruhan})");
        }
        self.selesai = true;
    }
}

// Rialo Edge (simulasi): ambil skor pertandingan ASLI dari internet.
fn ambil_skor(query: &str) -> Option<(String, String, i64, i64)> {
    let url = format!("https://www.thesportsdb.com/api/v1/json/3/searchevents.php?e={query}");
    let data: Value = ureq::get(&url).call().ok()?.into_json().ok()?;
    let events = data["event"].as_array()?;

    for ev in events {
        let hs = ev["intHomeScore"].as_str().and_then(|s| s.parse::<i64>().ok());
        let aw = ev["intAwayScore"].as_str().and_then(|s| s.parse::<i64>().ok());
        if let (Some(h), Some(a)) = (hs, aw) {
            let home = ev["strHomeTeam"].as_str().unwrap_or("?").to_string();
            let away = ev["strAwayTeam"].as_str().unwrap_or("?").to_string();
            return Some((home, away, h, a));
        }
    }
    None
}

fn main() {
    println!("=== RealResolve: banyak market self-resolving (data nyata) ===\n");

    // Daftar pertandingan + taruhannya: (query, [(nama, pilihan, jumlah)])
    let pertandingan = [
        (
            "Brazil_vs_Germany",
            vec![("Budi", Pilihan::Ya, 100u64), ("Sinta", Pilihan::Tidak, 60), ("Andi", Pilihan::Tidak, 40)],
        ),
        (
            "Argentina_vs_France",
            vec![("Dewi", Pilihan::Ya, 80u64), ("Riko", Pilihan::Tidak, 70), ("Tari", Pilihan::Ya, 50)],
        ),
        (
            "France_vs_Croatia",
            vec![("Joko", Pilihan::Ya, 120u64), ("Mira", Pilihan::Tidak, 30)],
        ),
    ];

    let mut total_semua: u64 = 0;
    let mut berhasil = 0;

    for (i, item) in pertandingan.iter().enumerate() {
        let query = item.0;
        let taruhan = &item.1;

        println!("----- MARKET #{} ({}) -----", i + 1, query);
        println!("Rialo Edge memanggil API skor...");

        match ambil_skor(query) {
            Some((home, away, hs, aw)) => {
                let mut market =
                    Market::baru(&format!("Apakah {home} (tuan rumah) menang lawan {away}?"));
                println!("Pertanyaan: {}", market.pertanyaan);
                for bet in taruhan {
                    market.pasang_taruhan(bet.0, bet.1, bet.2);
                }
                println!("Skor nyata dari API: {home} {hs} - {aw} {away}");
                println!("Deadline tercapai -> Execution Engine memicu resolve() otomatis.");
                market.resolve(hs > aw);
                total_semua += market.pool_ya + market.pool_tidak;
                berhasil += 1;
            }
            None => {
                println!("(skor belum tersedia di API, market ini dilewati)");
            }
        }
        println!();
    }

    println!("=== RINGKASAN ===");
    println!("Market berhasil di-resolve : {berhasil} dari {}", pertandingan.len());
    println!("Total taruhan terkumpul    : {total_semua} koin");
    println!("Semua resolve OTOMATIS dari skor dunia nyata - tanpa oracle, tanpa bot.");
}
