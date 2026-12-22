pub const SHEETS: [(&str, &str); 18] = [
    ("Umumiy hisobot", "Ko‘rsatkich|Qiymat|Izoh"),
    (
        "Buyurtmalar",
        "Buyurtma|Mijoz|Mahsulot|Artikul|Yaratilgan|Joriy holat|Reja, kg|Eni, mm|Reja, rulon|Ishlov, m|Ishlov, kg|Davrda tayyor, kg|Davr/reja, %|Reja − davr, kg|ID|Kod|Joriy sikl|Joriy oqim|Ombor holati|Ishlab chiqarildi|Yopildi|Natija",
    ),
    (
        "Texnik parametrlar",
        "Buyurtma|Artikul|Mahsulot|Material|Qatlam va mikron|Rang|Bosma|Val, mm|Kadr|Kadr, mm|Chet, mm|Chiqindi, %|Standart tomon|Izoh|Buyurtma ID",
    ),
    (
        "Ishchilar",
        "Sana|Ishchi|Lavozim|Buyurtma|Apparat|Rulon|Metr|Netto, kg|Chiqindi|Ish, buyurtma-soat|Qo‘lda pauza, soni|Pauza, min|Muzlatilgan, min|Metr/soat|Rulon ajratish, soni|Ajratilgandan keyin, min|Bosqich ID|Ishchi ID|Buyurtma ID|Apparat ID",
    ),
    (
        "Apparatlar",
        "Apparat|Jarayon|Buyurtmalar|Ishchilar|Rulon|Metr|Netto, kg|Chiqindi|Ish, buyurtma-soat|Qo‘lda pauza, soni|Pauza, min|Muzlatilgan, min|Metr/soat|Rulon ajratish, soni|Ajratilgandan keyin, min|Apparat ID",
    ),
    (
        "Jarayonlar",
        "Buyurtma|Apparat|Bosqich ID|Holat|Oldingi apparat|Keyingi apparat|Kutish, min|Amal|Ishchi|Boshlanish|Tugash|Daqiqa|Izoh|Buyurtma ID|Apparat ID|Ijrochi ID|Rol|Hodisa ID|Avvalgi holat|Amal kodi|Asl vaqt",
    ),
    (
        "Rulonlar",
        "Buyurtma|Apparat|Ishchi|Rulon ID|Artikul|Boshlanish|Tugash|Metr|Brutto, kg|Bobina, kg|Netto, kg|Diametr|Kadr|Qolip|Holat|Joylashuv|Joriy apparat|Keyingi apparat|Manba rulon|Sessiya|QR|Izoh|Buyurtma ID|Apparat ID|Bosqich ID|Ishchi ID|Rol|Mahsulot|Amal|Rulon holati|Versiya|Bobina nettoga kiradi|Vaqt manbasi|Yakuniy bosqich|Kirishlar soni|Chiqindi|Birlik",
    ),
    (
        "Xomashyo va sarf",
        "Buyurtma|Apparat|Ijrochi|Vaqt|Amal|Ombor|Artikul|Nomi|Shtrixkod|O‘zgarish|Birlik|Holat|Aralashma|Qoldiq|Spirt|Qoldiq spirt|Sof sarf spirt|Bo‘yoq|Qoldiq bo‘yoq|Sof sarf bo‘yoq|Qolip|Metr|Rulon|Egasi|Buyurtma ID|Apparat ID|Ishchi ID|Hodisa ID|Amal kodi|Avvalgi holat|Manba|Manba ID|Sof sarf|Sana|Ijrochi roli|Egasi roli|Ishchi",
    ),
    (
        "Chiqindi va qoldiqlar",
        "Buyurtma|Apparat|Ishchi|Vaqt|Manba|Bosma|Laminatsiya|Chet|Jami|Birlik|Bosma qoldiq, rulon|Plyonka, rulon|Bo‘yoq, kg|Nuqson|Izoh|Buyurtma ID|Apparat ID|Ishchi ID|Hisobot ID|Boshlanish",
    ),
    (
        "Ombor va tarix",
        "Buyurtma|Vaqt|Amal|Apparat|Ishchi|Rulon|Paddon|Ombor|Artikul|Miqdor|Birlik|Mas’ul|Avval|Keyin|Sabab|Buyurtma ID|Apparat ID|Bosqich ID|Ishchi ID|Hodisa ID|Zaxira ID",
    ),
    (
        "Kunlik tahlil",
        "Sana|Ishchi ID|Ishchi|Lavozim|Apparat ID|Apparat|Jarayon|Buyurtma ID|Buyurtma|Mijoz|Mahsulot|Artikul|Bosqich ID|Yakuniy bosqich|Rulon|Metr|Brutto, kg|Bobina, kg|Netto, kg|Tayyor, m|Tayyor, kg|Ma’lum metr|Ma’lum netto, kg|Metr yo‘q, dona|Netto yo‘q, dona|Rulon chiqindisi, kg|Faol, soniya|Qo‘lda pauza, soni|Pauza, soniya|Rulon ajratish, soni|Ajratilgandan keyin, soniya|Muzlatilgan, soniya|Metr/soat|Netto kg/soat|Birinchi rulon tugadi|Oxirgi rulon tugadi",
    ),
    (
        "Rulon manbalari",
        "Buyurtma|Chiqish ruloni ID|Kirish ruloni ID|Tartib|Manba turi|Manba apparati|Kirish QR|Sessiya|Buyurtma ID|Apparat ID|Bosqich ID|Ishchi ID|Tugash",
    ),
    (
        "Sessiyalar",
        "Buyurtma|Sessiya|Apparat|Joriy mas’ul|Rol|Joriy holat|Boshlandi|Yangilandi|So‘nggi amal|Mahsulotsiz yakun|Izoh|Muammo|Buyurtma ID|Apparat ID|Bosqich ID|Mas’ul ID",
    ),
    (
        "Paddon harakati",
        "Buyurtma|Vaqt|Amal|Paddon|Joriy joy|Rulon ID|Apparat|Ishlab chiqardi|Amalni bajardi|Buyurtma ID|Apparat ID|Bosqich ID|Ishchi ID|Paddon ID|Bog‘lanish ID",
    ),
    (
        "Chiqindi qutisi",
        "Buyurtma|Vaqt|Apparat|Ijrochi|Manba|Kiritildi, kg|Qayd etildi, kg|Sabab|Sessiya|Sikl ID|Buyurtma ID|Apparat ID|Bosqich ID|Ijrochi ID|Yozuv ID|Rol",
    ),
    (
        "Skanlar",
        "Buyurtma|Biriktirildi|Qaytarildi|Apparat|Ishchi|Kirish ruloni ID|Manba turi|Manba apparati|QR|Sessiya|Buyurtma ID|Apparat ID|Bosqich ID|Ishchi ID|Skan ID",
    ),
    (
        "Tuzatishlar",
        "Buyurtma|Rulon ID|Vaqt|Maydon|Avval|Keyin|Farq|Tuzatgan|Sabab|Hodisa ID|Buyurtma ID|Ishchi ID",
    ),
    ("Nazorat", "Ko‘rsatkich|Qiymat|Izoh"),
];
pub fn label(v: &str) -> &str {
    match v {
        "pending" => "Boshlanmagan",
        "not_started" => "Boshlanmagan",
        "running" => "Ishlayapti",
        "in_progress" => "Ishlayapti",
        "paused" => "Pauza",
        "frozen" => "Muzlatilgan",
        "completed" => "Tugallangan",
        "ready" => "Tayyor",
        "waiting" => "Kutmoqda",
        "in_use" => "Ishlatilmoqda",
        "processed" => "Ishlangan",
        "partially_completed" => "Qisman tugallangan",
        "waiting_next_stage" => "Keyingi bosqichni kutmoqda",
        "print_preflight" => "Bosmaga tayyorlash",
        "cancelled" => "Bekor qilingan",
        "released" => "Ochilgan",
        "aparatchi" => "Aparatchi",
        "rezka_master" => "Rezka ustasi",
        "start" => "Boshlash",
        "complete" => "Tugatish",
        "resume" => "Davom ettirish",
        "pause" => "Pauza",
        "freeze" => "Muzlatish",
        "roll_complete" => "Rulon tugadi",
        "detach_roll" => "Rulon ajratildi",
        "merge" => "Birlashtirish",
        "consumption_posted" => "Sarf",
        "consumption_reversed" => "Sarf bekor qilindi",
        "order_reserved" => "Band qilindi",
        "usage_started" => "Ishlatish boshlandi",
        "order_unreserved" => "Banddan olindi",
        "delivery_received" => "Qabul qilindi",
        "receipt_posted" => "Kirim",
        _ => v,
    }
}
