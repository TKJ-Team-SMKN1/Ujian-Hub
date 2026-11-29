use leptos::prelude::*;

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


const fn date_key(value: &str) -> u32 {
    let bytes = value.as_bytes();
    assert!(bytes.len() == 10);
    assert!(bytes[4] == b'-' && bytes[7] == b'-');

    let mut key = 0;
    let mut index = 0;
    while index < bytes.len() {
        if index != 4 && index != 7 {
            assert!(bytes[index] >= b'0' && bytes[index] <= b'9');
            key = key * 10 + (bytes[index] - b'0') as u32;
        }
        index += 1;
    }
    key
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

// Compile-time data checks: invalid schedule records must fail the Rust build.
const _: () = {
    let mut day_index = 0;
    while day_index < EXAM_DAYS.len() {
        let day = &EXAM_DAYS[day_index];

        assert!(!day.subjects.is_empty());

        if day_index > 0 {
            assert!(date_key(EXAM_DAYS[day_index - 1].iso_date) < date_key(day.iso_date));
        }

        let mut subject_index = 0;
        while subject_index < day.subjects.len() {
            assert!(!day.subjects[subject_index].is_empty());

            let mut other_index = subject_index + 1;
            while other_index < day.subjects.len() {
                assert!(!same_text(day.subjects[subject_index], day.subjects[other_index]));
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
    mount_to_body(App);
}
