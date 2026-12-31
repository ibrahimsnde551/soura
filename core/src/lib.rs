//! Soura core: بيانات السور (الاسم + عدد الآيات) ودوال JNI للاستدعاء من أندرويد.

pub struct Surah {
    pub name: &'static str,
    pub ayahs: u32,
}

pub const SURAHS: [Surah; 114] = [
    Surah { name: "الفاتحة", ayahs: 7 },
    Surah { name: "البقرة", ayahs: 286 },
    Surah { name: "آل عمران", ayahs: 200 },
    Surah { name: "النساء", ayahs: 176 },
    Surah { name: "المائدة", ayahs: 120 },
    Surah { name: "الأنعام", ayahs: 165 },
    Surah { name: "الأعراف", ayahs: 206 },
    Surah { name: "الأنفال", ayahs: 75 },
    Surah { name: "التوبة", ayahs: 129 },
    Surah { name: "يونس", ayahs: 109 },
    Surah { name: "هود", ayahs: 123 },
    Surah { name: "يوسف", ayahs: 111 },
    Surah { name: "الرعد", ayahs: 43 },
    Surah { name: "إبراهيم", ayahs: 52 },
    Surah { name: "الحجر", ayahs: 99 },
    Surah { name: "النحل", ayahs: 128 },
    Surah { name: "الإسراء", ayahs: 111 },
    Surah { name: "الكهف", ayahs: 110 },
    Surah { name: "مريم", ayahs: 98 },
    Surah { name: "طه", ayahs: 135 },
    Surah { name: "الأنبياء", ayahs: 112 },
    Surah { name: "الحج", ayahs: 78 },
    Surah { name: "المؤمنون", ayahs: 118 },
    Surah { name: "النور", ayahs: 64 },
    Surah { name: "الفرقان", ayahs: 77 },
    Surah { name: "الشعراء", ayahs: 227 },
    Surah { name: "النمل", ayahs: 93 },
    Surah { name: "القصص", ayahs: 88 },
    Surah { name: "العنكبوت", ayahs: 69 },
    Surah { name: "الروم", ayahs: 60 },
    Surah { name: "لقمان", ayahs: 34 },
    Surah { name: "السجدة", ayahs: 30 },
    Surah { name: "الأحزاب", ayahs: 73 },
    Surah { name: "سبأ", ayahs: 54 },
    Surah { name: "فاطر", ayahs: 45 },
    Surah { name: "يس", ayahs: 83 },
    Surah { name: "الصافات", ayahs: 182 },
    Surah { name: "ص", ayahs: 88 },
    Surah { name: "الزمر", ayahs: 75 },
    Surah { name: "غافر", ayahs: 85 },
    Surah { name: "فصلت", ayahs: 54 },
    Surah { name: "الشورى", ayahs: 53 },
    Surah { name: "الزخرف", ayahs: 89 },
    Surah { name: "الدخان", ayahs: 59 },
    Surah { name: "الجاثية", ayahs: 37 },
    Surah { name: "الأحقاف", ayahs: 35 },
    Surah { name: "محمد", ayahs: 38 },
    Surah { name: "الفتح", ayahs: 29 },
    Surah { name: "الحجرات", ayahs: 18 },
    Surah { name: "ق", ayahs: 45 },
    Surah { name: "الذاريات", ayahs: 60 },
    Surah { name: "الطور", ayahs: 49 },
    Surah { name: "النجم", ayahs: 62 },
    Surah { name: "القمر", ayahs: 55 },
    Surah { name: "الرحمن", ayahs: 78 },
    Surah { name: "الواقعة", ayahs: 96 },
    Surah { name: "الحديد", ayahs: 29 },
    Surah { name: "المجادلة", ayahs: 22 },
    Surah { name: "الحشر", ayahs: 24 },
    Surah { name: "الممتحنة", ayahs: 13 },
    Surah { name: "الصف", ayahs: 14 },
    Surah { name: "الجمعة", ayahs: 11 },
    Surah { name: "المنافقون", ayahs: 11 },
    Surah { name: "التغابن", ayahs: 18 },
    Surah { name: "الطلاق", ayahs: 12 },
    Surah { name: "التحريم", ayahs: 12 },
    Surah { name: "الملك", ayahs: 30 },
    Surah { name: "القلم", ayahs: 52 },
    Surah { name: "الحاقة", ayahs: 52 },
    Surah { name: "المعارج", ayahs: 44 },
    Surah { name: "نوح", ayahs: 28 },
    Surah { name: "الجن", ayahs: 28 },
    Surah { name: "المزمل", ayahs: 20 },
    Surah { name: "المدثر", ayahs: 56 },
    Surah { name: "القيامة", ayahs: 40 },
    Surah { name: "الإنسان", ayahs: 31 },
    Surah { name: "المرسلات", ayahs: 50 },
    Surah { name: "النبأ", ayahs: 40 },
    Surah { name: "النازعات", ayahs: 46 },
    Surah { name: "عبس", ayahs: 42 },
    Surah { name: "التكوير", ayahs: 29 },
    Surah { name: "الانفطار", ayahs: 19 },
    Surah { name: "المطففين", ayahs: 36 },
    Surah { name: "الانشقاق", ayahs: 25 },
    Surah { name: "البروج", ayahs: 22 },
    Surah { name: "الطارق", ayahs: 17 },
    Surah { name: "الأعلى", ayahs: 19 },
    Surah { name: "الغاشية", ayahs: 26 },
    Surah { name: "الفجر", ayahs: 30 },
    Surah { name: "البلد", ayahs: 20 },
    Surah { name: "الشمس", ayahs: 15 },
    Surah { name: "الليل", ayahs: 21 },
    Surah { name: "الضحى", ayahs: 11 },
    Surah { name: "الشرح", ayahs: 8 },
    Surah { name: "التين", ayahs: 8 },
    Surah { name: "العلق", ayahs: 19 },
    Surah { name: "القدر", ayahs: 5 },
    Surah { name: "البينة", ayahs: 8 },
    Surah { name: "الزلزلة", ayahs: 8 },
    Surah { name: "العاديات", ayahs: 11 },
    Surah { name: "القارعة", ayahs: 11 },
    Surah { name: "التكاثر", ayahs: 8 },
    Surah { name: "العصر", ayahs: 3 },
    Surah { name: "الهمزة", ayahs: 9 },
    Surah { name: "الفيل", ayahs: 5 },
    Surah { name: "قريش", ayahs: 4 },
    Surah { name: "الماعون", ayahs: 7 },
    Surah { name: "الكوثر", ayahs: 3 },
    Surah { name: "الكافرون", ayahs: 6 },
    Surah { name: "النصر", ayahs: 3 },
    Surah { name: "المسد", ayahs: 5 },
    Surah { name: "الإخلاص", ayahs: 4 },
    Surah { name: "الفلق", ayahs: 5 },
    Surah { name: "الناس", ayahs: 6 },
];

pub fn surah_count() -> usize {
    SURAHS.len()
}

pub fn surah_name(index: usize) -> Option<&'static str> {
    SURAHS.get(index).map(|s| s.name)
}

pub fn surah_ayahs(index: usize) -> Option<u32> {
    SURAHS.get(index).map(|s| s.ayahs)
}

pub fn total_ayahs() -> u32 {
    SURAHS.iter().map(|s| s.ayahs).sum()
}

#[allow(dead_code)]
mod jni_bridge {
    use super::*;
    use jni::objects::JClass;
    use jni::sys::{jint, jstring};
    use jni::JNIEnv;
    use std::ptr;

    fn to_jstring(env: &mut JNIEnv, s: &str) -> jstring {
        match env.new_string(s) {
            Ok(j) => j.into_raw(),
            Err(_) => ptr::null_mut(),
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_soura_app_SouraCore_surahCount(_env: JNIEnv, _class: JClass) -> jint {
        surah_count() as jint
    }

    #[no_mangle]
    pub extern "system" fn Java_com_soura_app_SouraCore_surahName(env: JNIEnv, _class: JClass, index: jint) -> jstring {
        let mut env = env;
        match surah_name(index as usize) {
            Some(name) => to_jstring(&mut env, name),
            None => ptr::null_mut(),
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_soura_app_SouraCore_surahAyahs(_env: JNIEnv, _class: JClass, index: jint) -> jint {
        surah_ayahs(index as usize).unwrap_or(0) as jint
    }

    #[no_mangle]
    pub extern "system" fn Java_com_soura_app_SouraCore_totalAyahs(_env: JNIEnv, _class: JClass) -> jint {
        total_ayahs() as jint
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_114_surahs() {
        assert_eq!(surah_count(), 114);
    }

    #[test]
    fn total_ayahs_is_6236() {
        assert_eq!(total_ayahs(), 6236);
    }

    #[test]
    fn first_and_last() {
        assert_eq!(surah_name(0), Some("الفاتحة"));
        assert_eq!(surah_ayahs(0), Some(7));
        assert_eq!(surah_name(113), Some("الناس"));
        assert_eq!(surah_ayahs(113), Some(6));
    }

    #[test]
    fn out_of_range_is_none() {
        assert_eq!(surah_name(114), None);
        assert_eq!(surah_ayahs(999), None);
    }

    #[test]
    fn all_ayahs_positive() {
        assert!(SURAHS.iter().all(|s| s.ayahs > 0 && !s.name.is_empty()));
    }
}
