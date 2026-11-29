use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Utama,
    Mapel,
}

#[derive(Clone, Copy)]
struct ExamDay {
    date: &'static str,
    iso_date: &'static str,
    weekday: &'static str,
    subjects: &'static [&'static str],
}

const EXAM_DAYS: &[ExamDay] = &[
    ExamDay {
        date: "30 November 2026",
        iso_date: "2026-11-30",
        weekday: "Senin",
        subjects: &["Pendidikan Agama", "ABM", "Pendidikan Pancasila"],
    },
    ExamDay {
        date: "1 Desember 2026",
        iso_date: "2026-12-01",
        weekday: "Selasa",
        subjects: &["Bahasa Indonesia", "Matematika"],
    },
    ExamDay {
        date: "2 Desember 2026",
        iso_date: "2026-12-02",
        weekday: "Rabu",
        subjects: &["Sejarah Indonesia", "Bahasa Inggris"],
    },
    ExamDay {
        date: "3 Desember 2026",
        iso_date: "2026-12-03",
        weekday: "Kamis",
        subjects: &["PJOK", "BMR"],
    },
    ExamDay {
        date: "4 Desember 2026",
        iso_date: "2026-12-04",
        weekday: "Jumat",
        subjects: &["Seni Budaya", "KIW", "Informatika", "MPP"],
    },
    ExamDay {
        date: "5 Desember 2026",
        iso_date: "2026-12-05",
        weekday: "Sabtu",
        subjects: &["DDPK", "KK", "IPAS", "Pendidikan Agama"],
    },
    ExamDay {
        date: "7 Desember 2026",
        iso_date: "2026-12-07",
        weekday: "Senin",
        subjects: &["KKA"],
    },
];

const fn parse_digits(bytes: &[u8], start: usize, end: usize) -> u32 {
    let mut value = 0;
    let mut index = start;
    while index < end {
        assert!(bytes[index] >= b'0' && bytes[index] <= b'9');
        value = value * 10 + (bytes[index] - b'0') as u32;
        index += 1;
    }
    value
}

const fn date_key(value: &str) -> u32 {
    let bytes = value.as_bytes();
    assert!(bytes.len() == 10);
    assert!(bytes[4] == b'-');
    assert!(bytes[7] == b'-');

    let year = parse_digits(bytes, 0, 4);
    let month = parse_digits(bytes, 5, 7);
    let day = parse_digits(bytes, 8, 10);

    assert!(year >= 1);
    assert!(month >= 1 && month <= 12);

    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        2 => {
            if leap_year {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    assert!(day >= 1 && day <= days_in_month);

    year * 10_000 + month * 100 + day
}

const fn weekday_index(value: &str) -> u32 {
    let bytes = value.as_bytes();
    let year = parse_digits(bytes, 0, 4);
    let month = parse_digits(bytes, 5, 7);
    let day = parse_digits(bytes, 8, 10);
    let previous_year = year - 1;
    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);

    let days_before_month = match month {
        1 => 0,
        2 => 31,
        3 => 59,
        4 => 90,
        5 => 120,
        6 => 151,
        7 => 181,
        8 => 212,
        9 => 243,
        10 => 273,
        11 => 304,
        12 => 334,
        _ => panic!("invalid month"),
    };

    let leap_adjustment = if leap_year && month > 2 { 1 } else { 0 };
    let days_before_year =
        previous_year + previous_year / 4 - previous_year / 100 + previous_year / 400;
    (days_before_year + days_before_month + leap_adjustment + day - 1) % 7
}

const fn same_text(left: &str, right: &str) -> bool {
    let left_bytes = left.as_bytes();
    let right_bytes = right.as_bytes();
    if left_bytes.len() != right_bytes.len() {
        return false;
    }

    let mut index = 0;
    while index < left_bytes.len() {
        if left_bytes[index] != right_bytes[index] {
            return false;
        }
        index += 1;
    }
    true
}

const fn weekday_matches(date: &str, weekday: &str) -> bool {
    match weekday_index(date) {
        0 => same_text(weekday, "Senin"),
        1 => same_text(weekday, "Selasa"),
        2 => same_text(weekday, "Rabu"),
        3 => same_text(weekday, "Kamis"),
        4 => same_text(weekday, "Jumat"),
        5 => same_text(weekday, "Sabtu"),
        6 => same_text(weekday, "Minggu"),
        _ => false,
    }
}

// Compile-time data checks: invalid schedule records must fail the Rust build.
const _: () = {
    let mut day_index = 0;
    while day_index < EXAM_DAYS.len() {
        let day = &EXAM_DAYS[day_index];

        assert!(!day.date.is_empty());
        assert!(date_key(day.iso_date) > 0);
        assert!(!day.subjects.is_empty());
        assert!(weekday_matches(day.iso_date, day.weekday));

        if day_index > 0 {
            assert!(date_key(EXAM_DAYS[day_index - 1].iso_date) < date_key(day.iso_date));
        }

        let mut subject_index = 0;
        while subject_index < day.subjects.len() {
            assert!(!day.subjects[subject_index].is_empty());

            let mut other_index = subject_index + 1;
            while other_index < day.subjects.len() {
                assert!(!same_text(
                    day.subjects[subject_index],
                    day.subjects[other_index]
                ));
                other_index += 1;
            }

            subject_index += 1;
        }

        day_index += 1;
    }
};

#[component]
fn App() -> impl IntoView {
    let (active_tab, set_active_tab) = signal(Tab::Utama);

    view! {
        <div class="app-shell">
            <a class="skip-link" href="#main-content">"Lewati ke konten utama"</a>
            <header class="site-header">
                <a class="brand" href="/" aria-label="HUB UJIAN SMKN 1 MANDAU">
                    <span class="brand-mark" aria-hidden="true">"UH"</span>
                    <span class="brand-copy">
                        <strong>"HUB UJIAN"</strong>
                        <small>"SMK NEGERI 1 MANDAU"</small>
                    </span>
                </a>
                <span class="session-label">"SEMESTER GANJIL 2026/2027"</span>
            </header>

            <main id="main-content" tabindex="-1">
                <section class="hero" aria-labelledby="page-title">
                    <p class="eyebrow">"PUSAT INFORMASI ASESMEN"</p>
                    <h1 id="page-title">"Satu tempat untuk informasi ujian."</h1>
                    <p class="hero-description">
                        "Akses hub ujian mata pelajaran, ujian kejuruan, dan jadwal mata pelajaran."
                    </p>
                </section>

                <nav class="tab-list" aria-label="Pilihan tampilan">
                    <button
                        class="tab-button"
                        class:active=move || active_tab.get() == Tab::Utama
                        id="tab-utama"
                        type="button"
                        aria-controls="panel-utama"
                        aria-pressed=move || active_tab.get() == Tab::Utama
                        on:click=move |_| set_active_tab.set(Tab::Utama)
                    >
                        <span class="tab-index">"01"</span>
                        <span>"Utama"</span>
                    </button>
                    <button
                        class="tab-button"
                        class:active=move || active_tab.get() == Tab::Mapel
                        id="tab-mapel"
                        type="button"
                        aria-controls="panel-mapel"
                        aria-pressed=move || active_tab.get() == Tab::Mapel
                        on:click=move |_| set_active_tab.set(Tab::Mapel)
                    >
                        <span class="tab-index">"02"</span>
                        <span>"Mapel Ujian"</span>
                    </button>
                </nav>

                <section
                    id="panel-utama"
                    class="tab-panel"
                    role="region"
                    aria-labelledby="tab-utama"
                    hidden=move || active_tab.get() != Tab::Utama
                >
                    <div class="section-heading">
                        <div>
                            <p class="eyebrow">"PILIH KATEGORI"</p>
                            <h2>"Hub Ujian"</h2>
                        </div>
                        <span class="section-count">"02 KATEGORI"</span>
                    </div>

                    <div class="hub-grid">
                        <article class="hub-card">
                            <div class="card-symbol" aria-hidden="true">"01"</div>
                            <p class="card-kicker">"ASESMEN UMUM"</p>
                            <h3>"Hub Ujian Mata Pelajaran"</h3>
                            <p>"Pusat tautan ujian untuk mata pelajaran umum."</p>
                            <div class="empty-note">
                                <span class="status-dot"></span>
                                <span>"Tautan menunggu verifikasi sumber."</span>
                            </div>
                        </article>

                        <article class="hub-card vocational">
                            <div class="card-symbol" aria-hidden="true">"02"</div>
                            <p class="card-kicker">"ASESMEN KOMPETENSI"</p>
                            <h3>"Hub Ujian Kejuruan"</h3>
                            <p>"Pusat tautan ujian untuk mata pelajaran kejuruan."</p>
                            <div class="empty-note">
                                <span class="status-dot"></span>
                                <span>"Tautan menunggu verifikasi sumber."</span>
                            </div>
                        </article>
                    </div>
                    <p class="panel-footnote">
                        "Tautan ujian hanya akan ditampilkan setelah alamat sumber diperiksa."
                    </p>
                </section>

                <section
                    id="panel-mapel"
                    class="tab-panel"
                    role="region"
                    aria-labelledby="tab-mapel"
                    hidden=move || active_tab.get() != Tab::Mapel
                >
                    <div class="section-heading">
                        <div>
                            <p class="eyebrow">"KALENDER ASESMEN"</p>
                            <h2>"Daftar Mapel Ujian"</h2>
                        </div>
                        <span class="section-count">"7 HARI UJIAN"</span>
                    </div>
                    <p class="schedule-intro">
                        "Daftar mata pelajaran berdasarkan jadwal resmi Ujian Semester Ganjil Tahun Pelajaran 2026/2027."
                    </p>

                    <div class="schedule-list">
                        {EXAM_DAYS.iter().map(|day| {
                            view! {
                                <article class="schedule-day">
                                    <div class="date-block">
                                        <span class="weekday">{day.weekday}</span>
                                        <time datetime=day.iso_date><strong>{day.date}</strong></time>
                                    </div>
                                    <ul class="subject-list">
                                        {day.subjects.iter().map(|subject| view! {
                                            <li>{*subject}</li>
                                        }).collect_view()}
                                    </ul>
                                </article>
                            }
                        }).collect_view()}
                    </div>
                    <p class="panel-footnote">
                        "Informasi ini hanya menampilkan daftar mata pelajaran dan tanggal ujian, tanpa pencarian tautan ujian."
                    </p>
                </section>
            </main>

            <footer class="site-footer">
                <span>"HUB UJIAN SMKN 1 MANDAU"</span>
                <span>"Informasi • Navigasi • Pendidikan"</span>
            </footer>
        </div>
    }
}

fn main() {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .expect("browser document must be available");

    let app_root = document
        .get_element_by_id("app-root")
        .expect("the #app-root mount element must exist")
        .dyn_into::<web_sys::HtmlElement>()
        .expect("#app-root must be an HTML element");

    // Mount first; hide the fallback only after the Leptos view is created.
    let mount_handle = leptos::mount::mount_to(app_root, App);
    if let Some(fallback) = document.get_element_by_id("static-fallback") {
        let _ = fallback.set_attribute("hidden", "");
    }
    mount_handle.forget();
}
