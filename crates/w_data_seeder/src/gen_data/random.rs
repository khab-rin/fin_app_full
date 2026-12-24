use rand::{RngExt};

use shared_lib::primitives::frozen::text::*;
use shared_lib::primitives::composite::implements::RasBicAcc;
use shared_lib::service::parsers::dadata::implements::AddressData;
use shared_lib::primitives::frozen::text_base::String1_1000;
use shared_lib::sql_models::operation::account::{Account};
use shared_lib::sql_models::operation::implements::{DocType};


const FIRST_FOUR: [u32; 36] = [1655, 1657, 1658, 1659, 1660, 1650, 7701, 7702, 7703, 7704, 7705, 7706, 7707, 7708, 7709, 7710, 7714, 7715, 7724, 7728, 7736, 7801, 7802, 7804, 7810, 7813, 7814, 7840, 7841, 7842, 6670, 6671, 5406, 5407, 2310, 2311];
const COMP_TYPE: [CompType; 40] = {
    let mut arr = [CompType::ComEnt; 40];
    arr[10] = CompType::Gov;
    arr[20] = CompType::Gov;
    arr[30] = CompType::Bank;
    arr
};

const COMP_STATUS: [CompStatus; 50] = {
    let mut arr = [CompStatus::Active; 50];
    arr[10] = CompStatus::Bankrupt;
    arr[20] = CompStatus::Liquidated;
    arr[30] = CompStatus::Reorganizing;
	arr[40] = CompStatus::Liquidating;
    arr
};

const COMP_OPF: [&str; 50] = {
    let mut arr = ["12300"; 50];
    arr[10] = "12247";
    arr[20] = "12267";
    arr[30] = "75203";
    arr
};


pub fn generate_random_comp_inn() -> CompInn {
    let mut rng = rand::rng();
    let weights: [u32; 9] = [2, 4, 10, 3, 5, 9, 4, 6, 8];

    
	let mut digits = [0u8; 10];

	let ind: usize = rng.random_range(0..=35);
	let mut val = FIRST_FOUR[ind];

	for i in (0..4).rev() {
		digits[i] = (val % 10) as u8;
		val /= 10;
	}

	for i in 4..9 {
		digits[i] = rng.random_range(0..=9);
	}

	let sum: u32 = digits[..9]
		.iter()
		.zip(weights.iter())
		.map(|(&d, &w)| (d as u32) * w)
		.sum();

	digits[9] = ((sum % 11) % 10) as u8;

	let inn_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

	if let Ok(valid_inn) = CompInn::new(&inn_str) {
		valid_inn
	} else {
		generate_random_comp_inn()
	}
    
}


pub fn generate_random_kpp() -> Kpp {
    let mut rng = rand::rng();

    let mut kpp: [u8; 9] = [0; 9];

    let mut val = FIRST_FOUR[rng.random_range(0..FIRST_FOUR.len())];

    for i in (0..4).rev() {
        kpp[i] = (val % 10) as u8;
        val /= 10;
    }

    for i in 4..9 {
		kpp[i] = rng.random_range(0..=9) as u8;
    }

	let s: String = kpp.into_iter().map(|x| (x + b'0') as char).collect();

    if let Ok(res) = Kpp::new(&s) {
		res
	} else {
		generate_random_kpp()
	}
}

pub fn generate_comp_status(i: usize) -> CompStatus {
	COMP_STATUS[i % COMP_STATUS.len()]
}

pub fn generate_comp_type(i: usize) -> CompType {
	COMP_TYPE[i % COMP_TYPE.len()]
}

pub fn gen_ran_str(l: usize) -> String {
	let mut rng = rand::rng();
	let mut res: Vec<char> = vec![];

	res.push(rng.random_range(b'A'..=b'Z') as char);
	for _ in 0..l-1 {
		res.push(rng.random_range(b'a'..=b'z') as char);
	}
	res.into_iter().collect()
}

pub fn gen_ran_dig_str(l: usize) -> String {
	let mut rng = rand::rng();
	let mut res: Vec<char> = vec![];
	for _ in 0..l {
		res.push(rng.random_range(b'0'..=b'9') as char);
	}
	res.into_iter().collect()
}

pub fn gen_ran_opf(l: usize) -> &'static str {
	COMP_OPF[l % COMP_OPF.len()]
}

pub fn gen_ran_ogrn() -> Ogrn {

    let mut rng = rand::rng();
    let mut digits = [0u8; 13];

    digits[0] = if rng.random_bool(0.5) { 1 } else { 5 };

    let year: u8 = rng.random_range(2..=26);
    digits[1] = year / 10;
    digits[2] = year % 10;

    let region: u8 = rng.random_range(1..=99);
    digits[3] = region / 10;
    digits[4] = region % 10;

    for i in 5..12 {
        digits[i] = rng.random_range(0..=9);
    }

    let head: u64 = digits[..12]
        .iter()
        .fold(0, |acc, &d| acc * 10 + (d as u64));

    digits[12] = ((head % 11) % 10) as u8;

    let ogrn_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_ogrn) = Ogrn::new(&ogrn_str) {
        valid_ogrn
    } else {
        gen_ran_ogrn()
    }
}


pub fn gen_ran_okpo() -> Okpo {
    let mut rng = rand::rng();
    let mut digits = [0u8; 8];
    for i in 0..7 {
        digits[i] = rng.random_range(0..=9);
    }
    if digits[..7].iter().all(|&d| d == 0) {
        digits[6] = 1;
    }

    let sum1: u32 = digits[..7]
        .iter()
        .enumerate()
        .map(|(i, &d)| (d as u32) * ((i as u32 % 10) + 1))
        .sum();

    let mut remainder = sum1 % 11;
    if remainder == 10 {
        let sum2: u32 = digits[..7]
            .iter()
            .enumerate()
            .map(|(i, &d)| (d as u32) * (((i as u32 + 2) % 10) + 1))
            .sum();

        remainder = sum2 % 11;
        if remainder == 10 {
            remainder = 0;
        }
    }

    digits[7] = remainder as u8;

    let okpo_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_okpo) = Okpo::new(&okpo_str) {
        valid_okpo
    } else {
        gen_ran_okpo()
    }
}


pub fn gen_ran_oktmo() -> Oktmo {
    let mut rng = rand::rng();
    let mut digits = [0u8; 8];

    let region: u8 = rng.random_range(1..=99);
    digits[0] = region / 10;
    digits[1] = region % 10;

    
    let level_types = [3, 6, 7, 8];
    digits[2] = level_types[rng.random_range(0..level_types.len())];

    for i in 3..8 {
        digits[i] = rng.random_range(0..=9);
    }

    let oktmo_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_oktmo) = Oktmo::new(&oktmo_str) {
        valid_oktmo
    } else {
        gen_ran_oktmo()
    }
}


pub fn gen_ran_okogu() -> Okogu {
    let mut rng = rand::rng();
    let mut digits = [0u8; 7];

    let prefixes: [u16; 6] = [4210, 4210, 4210, 4100, 1310, 1320];
    let mut val = prefixes[rng.random_range(0..prefixes.len())];

    for i in (0..4).rev() {
        digits[i] = (val % 10) as u8;
        val /= 10;
    }

	let tail: u16 = rng.random_range(1..=999);
    digits[4] = (tail / 100) as u8;
    digits[5] = ((tail / 10) % 10) as u8;
    digits[6] = (tail % 10) as u8;

    let okogu_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_okogu) = Okogu::new(&okogu_str) {
        valid_okogu
    } else {
        gen_ran_okogu()
    }
}


pub fn gen_ran_okfs() -> Okfs {
    let mut rng = rand::rng();
    let codes = [12,13, 14, 16, 23, 34];
    let code: u8 = codes[rng.random_range(0..codes.len())];
    let okfs_str = format!("{:02}", code);
    if let Ok(valid_okfs) = Okfs::new(&okfs_str) {
        valid_okfs
    } else {
        gen_ran_okfs()
    }
}


pub fn gen_ran_okved() -> Okved {
    let mut rng = rand::rng();

    let classes = vec![
        "01", "10", "25", "41", "43", "45", "46", "47", 
        "49", "52", "56", "62", "63", "68", "69", "70", "71", "73", "82", "96"
	];

    let class = classes[rng.random_range(0..classes.len())];

    let okved_str = match rng.random_range(0..=4) {
        0 => class.to_string(),
        1 => format!("{}.{:02}", class, rng.random_range(1..=99)),
        2 => format!("{}.{:02}.{}", class, rng.random_range(1..=99), rng.random_range(1..=9)),
        _ => format!("{}.{:02}.{:02}", class, rng.random_range(1..=99), rng.random_range(10..=99)),
    };

    if let Ok(valid_okved) = Okved::new(&okved_str) {
        valid_okved
    } else {
        gen_ran_okved()
    }
}



pub fn gen_ran_addr_data() -> AddressData {
    let gen_box_str = || Some(gen_ran_str(10).into_boxed_str());
    let gen_box_uuid = || Some(BoxUuid::unchecked(uuid::Uuid::new_v4()));

    AddressData {
        address_egrul: Some(String1_1000::unchecked(&gen_ran_str(10))),
        fias_id_full: gen_box_uuid(),
        fias_level: gen_box_str(),
        oktmo_address: gen_box_str(),
        postal_code: gen_box_str(),

        lev_1_type: gen_box_str(),
        lev_1_name: gen_box_str(),
        lev_1_fias: gen_box_uuid(),

        lev_3_type: gen_box_str(),
        lev_3_name: gen_box_str(),
        lev_3_fias: gen_box_uuid(),

        lev_4_type: gen_box_str(),
        lev_4_name: gen_box_str(),
        lev_4_fias: gen_box_uuid(),

        lev_5_type: gen_box_str(),
        lev_5_name: gen_box_str(),
        lev_5_fias: gen_box_uuid(),

        lev_6_type: gen_box_str(),
        lev_6_name: gen_box_str(),
        lev_6_fias: gen_box_uuid(),

        lev_8_type: gen_box_str(),
        lev_8_name: gen_box_str(),
        lev_8_fias: gen_box_uuid(),

        lev_9_type: gen_box_str(),
        lev_9_name: gen_box_str(),
        lev_9_fias: gen_box_uuid(),

        lev_9_1_type: gen_box_str(),
        lev_9_1_name: gen_box_str(),

        lev_10_type: gen_box_str(),
        lev_10_name: gen_box_str(),
        lev_10_fias: gen_box_uuid(),
    }
}


pub fn gen_rand_phone() -> Phone {
    let mut rng = rand::rng();
    let mut digits = [0u8; 11];

    digits[0] = if rng.random_bool(0.5) { 8 } else { 7 };
    digits[1] = 9;

    for i in 2..11 {
        digits[i] = rng.random_range(0..=9);
    }

    let phone_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_phone) = Phone::new(&phone_str) {
        valid_phone
    } else {
        gen_rand_phone()
    }
}


pub fn gen_ran_ras_bic_acc() -> RasBicAcc {
    let mut rng = rand::rng();
    let mut bic_digits = [0u8; 9];
    bic_digits[0] = 0;
    bic_digits[1] = if rng.random_bool(0.5) { 4 } else { 1 };
    for i in 2..9 {
        bic_digits[i] = rng.random_range(0..=9);
    }
	let mut acc_digits = [0u8; 20];
    acc_digits[0] = 4;
    acc_digits[1] = 0;
    acc_digits[2] = 7;
    acc_digits[3] = 0;
    acc_digits[4] = 2;

    acc_digits[5] = 8;
    acc_digits[6] = 1;
    acc_digits[7] = 0;

    acc_digits[8] = 0;

    for i in 9..20 {
        acc_digits[i] = rng.random_range(0..=9);
    }

    let weights = vec![
        7, 1, 3, 7, 1, 3, 7, 1, 3, 7, 1, 3, 7, 1, 3, 7, 1, 3, 7, 1, 3, 7, 1
	];
    let mut sum: u32 = bic_digits[6..9]
        .iter()
        .enumerate()
        .map(|(i, &d)| ((d as u32) * weights[i]) % 10)
        .sum();

    sum += acc_digits
        .iter()
        .enumerate()
        .map(|(i, &d)| ((d as u32) * weights[i + 3]) % 10)
        .sum::<u32>();

    acc_digits[8] = (((sum % 10) * 3) % 10) as u8;

    let bic_str: String = bic_digits.iter().map(|d| (b'0' + d) as char).collect();
    let acc_str: String = acc_digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_pair) = RasBicAcc::new(bic_str.as_str(), acc_str.as_str()) {
        valid_pair
    } else {
        gen_ran_ras_bic_acc()
    }
}



pub fn gen_ran_pers_inn() -> PersInn {
    let mut rng = rand::rng();
    let d11_weights = vec!(7, 2, 4, 10, 3, 5, 9, 4, 6, 8);
    let d12_weights = vec!(3, 7, 2, 4, 10, 3, 5, 9, 4, 6, 8);

    let mut digits = [0u8; 12];
    let ind: usize = rng.random_range(0..=35);
    let mut val = FIRST_FOUR[ind];

    for i in (0..4).rev() {
        digits[i] = (val % 10) as u8;
        val /= 10;
    }
    for i in 4..10 {
        digits[i] = rng.random_range(0..=9);
    }

    let sum11: u32 = digits[..10]
        .iter()
        .zip(d11_weights.iter())
        .map(|(&d, &w)| (d as u32) * w)
        .sum();
    digits[10] = ((sum11 % 11) % 10) as u8;

    let sum12: u32 = digits[..11]
        .iter()
        .zip(d12_weights.iter())
        .map(|(&d, &w)| (d as u32) * w)
        .sum();
    digits[11] = ((sum12 % 11) % 10) as u8;

    let inn_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_inn) = PersInn::new(&inn_str) {
        valid_inn
    } else {
        gen_ran_pers_inn()
    }
}


pub fn gen_ran_snils() -> Snils {
    let mut rng = rand::rng();
    let mut digits = [0u8; 11];

    let mut num: u32 = rng.random_range(1..=999_999_999);
    let snils_num = num as u64;

    for i in (0..9).rev() {
        digits[i] = (num % 10) as u8;
        num /= 10;
    }
    let checksum: u32 = if snils_num > 1_001_998 {
        let sum: u32 = digits[..9]
            .iter()
            .zip((1..=9).rev())
            .map(|(&d, w)| (d as u32) * w)
            .sum();

        match sum % 101 {
            100 | 101 => 0,
            s => s,
        }
    } else {
        rng.random_range(0..=99)
    };

    digits[9] = (checksum / 10) as u8;
    digits[10] = (checksum % 10) as u8;

    let snils_str: String = digits.iter().map(|d| (b'0' + d) as char).collect();

    if let Ok(valid_snils) = Snils::new(&snils_str) {
        valid_snils
    } else {
        gen_ran_snils()
    }
}


pub fn gen_ran_email() -> Email {
    let mut rng = rand::rng();

    let domains = vec!["mail.ru","yandex.ru","gmail.com","bk.ru","inbox.ru","list.ru","rambler.ru","company.ru",];

    let local_len = rng.random_range(5..=12);
    let local_part: String = (0..local_len)
        .map(|i| {
            if i == 0 || rng.random_bool(0.75) {
                rng.random_range(b'a'..=b'z') as char
            } else {
                rng.random_range(b'0'..=b'9') as char
            }
        })
        .collect();

    let domain = domains[rng.random_range(0..domains.len())];
    let email_str = format!("{}@{}", local_part, domain);

    if let Ok(valid_email) = Email::new(&email_str) {
        valid_email
    } else {
        gen_ran_email()
    }
}

pub fn gen_ran_acc() -> Account {
	let mut rng = rand::rng();

	let acc_num = rng.random_range(1..=99);
	let acc_str = format!("{acc_num:02}");

	if let Ok(acc) = acc_str.parse::<Account>() {
		acc
	} else {
		gen_ran_acc()
	}
}

pub fn get_ran_doc_t(n: usize) -> DocType {
    match n % 21 {
        0 => DocType::BankOrder,
        1 => DocType::PaymentOrder,
        2 => DocType::PaymentOrderDoc,
        3 => DocType::PaymentClaim,
        4 => DocType::CollectionOrder,
        5 => DocType::BankStatement,
        6 => DocType::CashReceipt,
        7 => DocType::CashVoucher,
        8 => DocType::CashCheck,
        9 => DocType::WaybillTorg12,
        10 => DocType::Upd,
        11 => DocType::TransportWaybill,
        12 => DocType::AcceptanceAct,
        13 => DocType::ServiceAct,
        14 => DocType::VatInvoice,
        15 => DocType::PaymentInvoice,
        16 => DocType::ReconciliationAct,
        17 => DocType::AccountingNote,
        18 => DocType::WriteOffAct,
        19 => DocType::CorrectionAct,
        _ => DocType::Other,
    }
}