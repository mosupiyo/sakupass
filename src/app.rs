use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
};
use rand::RngExt;

const MIN_LENGTH: usize = 4;
const MAX_LENGTH: usize = 32;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Router>
            <Routes fallback=|| "ページが見つかりません。">
                <Route path=StaticSegment("") view=Home/>
            </Routes>
        </Router>
    }
}

#[component]
fn Home() -> impl IntoView {
    let length = RwSignal::new(12usize);
    let position = move || {
        let ratio = (length.get() - MIN_LENGTH) as f64 / (MAX_LENGTH - MIN_LENGTH) as f64;
        format!("{}%", ratio * 100.0)
    };
    let uppercase = RwSignal::new(true);
    let lowercase = RwSignal::new(true);
    let numbers = RwSignal::new(true);
    let symbols = RwSignal::new(true);
    let fully_random = RwSignal::new(false);
    let mode = move || {
        if fully_random.get() {
            return Mode::FullyRandom;
        }
        Mode::Required([
            uppercase.get(),
            lowercase.get(),
            numbers.get(),
            symbols.get(),
        ])
    };
    let no_selection = move || mode() == Mode::Required([false; 4]);

    let (value, set_value) =
        signal(generate_password(length.get_untracked(), untrack(mode)).unwrap_or_default());
    let copy_label = RwSignal::new("コピー");
    let copy = move |_| {
        let password = value.get_untracked();
        let window = window();
        if !window.is_secure_context() {
            copy_label.set("長押しでコピーしてください");
            return;
        }
        let request = window.navigator().clipboard().write_text(&password);
        leptos::task::spawn_local(async move {
            let result = wasm_bindgen_futures::JsFuture::from(request).await;
            if value.get_untracked() == password {
                copy_label.set(if result.is_ok() {
                    "コピーしました"
                } else {
                    "長押しでコピーしてください"
                });
            }
        });
    };

    view! {
        <main>
            <h1><img src="mark.svg" alt="" width="36" height="36"/>"SakuPass"</h1>
            <section class="result" aria-label="生成結果">
                <h2>"パスワード"</h2>
                <output class="password" class:long=move || { value.get().len() > 14 } dir="ltr">{value}</output>
                <button class="copy" on:click=copy aria-live="polite">
                    <svg viewBox="0 0 24 24" aria-hidden="true">
                        <rect x="8" y="8" width="13" height="13" rx="3"/>
                        <path d="M15 5a2 2 0 0 0-2-2H6a3 3 0 0 0-3 3v7a2 2 0 0 0 2 2"/>
                    </svg>
                    {copy_label}
                </button>
            </section>
            <section class="settings" aria-label="生成設定">
                <div class="length">
                    <label for="length-slider">"文字数"</label>
                    <div class="stepper">
                        <button aria-label="1文字減らす" disabled=move || { length.get() <= MIN_LENGTH }
                            on:click=move |_| length.update(|n| *n = (*n - 1).max(MIN_LENGTH))>"−"</button>
                        <output for="length-slider">{length}</output>
                        <button aria-label="1文字増やす" disabled=move || { length.get() >= MAX_LENGTH }
                            on:click=move |_| length.update(|n| *n = (*n + 1).min(MAX_LENGTH))>"＋"</button>
                    </div>
                </div>
                <div class="range">
                    <span>{MIN_LENGTH}</span>
                    <input id="length-slider" type="range" min=MIN_LENGTH max=MAX_LENGTH
                        style:--progress=position prop:value=length
                        on:input=move |ev| {
                            if let Ok(n) = event_target_value(&ev).parse::<usize>() {
                                length.set(n.clamp(MIN_LENGTH, MAX_LENGTH));
                            }
                        }/>
                    <span>{MAX_LENGTH}</span>
                </div>
                <fieldset class="modes">
                    <legend>"生成方法"</legend>
                    <div>
                        {[(false, "文字種を指定"), (true, "完全ランダム")].into_iter().map(|(random, label)| view! {
                            <label>
                                <input type="radio" name="mode" prop:checked=move || fully_random.get() == random
                                    on:change=move |_| fully_random.set(random)/>
                                <span>{label}</span>
                            </label>
                        }).collect_view()}
                    </div>
                </fieldset>
                <p class="hint" class:error=no_selection aria-live="polite">
                    {move || if fully_random.get() {
                        "全4種類の中から1文字ずつランダムに選びます。"
                    } else if no_selection() {
                        "文字種を1つ以上選んでください。"
                    } else {
                        "選んだ種類をそれぞれ1文字以上含めます。"
                    }}
                </p>
                <fieldset class="types" disabled=fully_random aria-label="文字種">
                    {[(uppercase,"ABC","英大文字"),(lowercase,"abc","英小文字"),(numbers,"123","数字"),(symbols,"!?#","記号")]
                        .into_iter().map(|(selected, sample, label)| view! {
                        <label>
                            <input type="checkbox" aria-label=label
                                prop:checked=move || fully_random.get() || selected.get()
                                on:change=move |ev| selected.set(event_target_checked(&ev))/>
                            <span><b aria-hidden="true">{sample}</b>{label}<i aria-hidden="true"></i></span>
                        </label>
                    }).collect_view()}
                </fieldset>
            </section>
            <button class="generate" disabled=no_selection on:click=move |_| {
                if let Some(password) = generate_password(length.get_untracked(), untrack(mode)) {
                    set_value.set(password);
                    copy_label.set("コピー");
                    window().scroll_to_with_x_and_y(0.0, 0.0);
                }
            }>
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M20.5 10a8.7 8.7 0 0 0-15-4L3 9m0-6v6h6M3.5 14a8.7 8.7 0 0 0 15 4l2.5-3m0 6v-6h-6"/>
                </svg>
                "パスワードを生成"
            </button>
        </main>
    }
}

const CHARSETS: [&[u8]; 4] = [
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    b"abcdefghijklmnopqrstuvwxyz",
    b"0123456789",
    b"!@#$%^&*()_+-=[]{}|;:,.<>?",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Required([bool; 4]),
    FullyRandom,
}

impl Mode {
    fn character_rules(self) -> (Vec<u8>, Vec<&'static [u8]>) {
        match self {
            Self::FullyRandom => (CHARSETS.concat(), Vec::new()),
            Self::Required(enabled) => {
                let required: Vec<_> = CHARSETS
                    .into_iter()
                    .zip(enabled)
                    .filter_map(|(chars, on)| on.then_some(chars))
                    .collect();
                (required.concat(), required)
            }
        }
    }
}

fn generate_password(length: usize, mode: Mode) -> Option<String> {
    let (pool, required) = mode.character_rules();
    if pool.is_empty() || !(MIN_LENGTH..=MAX_LENGTH).contains(&length) || length < required.len() {
        return None;
    }

    let mut rng = rand::rng();
    // 条件を満たす文字列の出現確率が偏らないよう、足りない文字種があれば全体を引き直す。
    loop {
        let password: String = (0..length)
            .map(|_| char::from(pool[rng.random_range(0..pool.len())]))
            .collect();
        if required
            .iter()
            .all(|group| password.bytes().any(|c| group.contains(&c)))
        {
            return Some(password);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fully_random_allows_all_characters_without_requirements() {
        let (pool, required) = Mode::FullyRandom.character_rules();
        assert_eq!(pool, CHARSETS.concat());
        assert!(required.is_empty());
        for length in MIN_LENGTH..=MAX_LENGTH {
            let password = generate_password(length, Mode::FullyRandom).unwrap();
            assert_eq!(password.len(), length);
            assert!(password.bytes().all(|c| pool.contains(&c)));
        }
    }

    #[test]
    fn respects_every_length_and_character_selection() {
        for mask in 1..16 {
            let enabled = std::array::from_fn(|i| mask & (1 << i) != 0);
            for length in MIN_LENGTH..=MAX_LENGTH {
                let password = generate_password(length, Mode::Required(enabled)).unwrap();
                assert_eq!(password.len(), length);
                for (group, on) in CHARSETS.into_iter().zip(enabled) {
                    assert_eq!(password.bytes().any(|c| group.contains(&c)), on);
                }
                assert!(
                    password
                        .bytes()
                        .all(|c| CHARSETS.iter().any(|g| g.contains(&c)))
                );
            }
        }
    }

    #[test]
    fn rejects_invalid_settings() {
        assert_eq!(generate_password(12, Mode::Required([false; 4])), None);
        for mode in [Mode::FullyRandom, Mode::Required([true; 4])] {
            assert_eq!(generate_password(MIN_LENGTH - 1, mode), None);
            assert_eq!(generate_password(MAX_LENGTH + 1, mode), None);
        }
    }

    #[test]
    fn test_generate_password_different() {
        let settings = Mode::Required([true, true, true, false]);
        let pass1 = generate_password(12, settings).unwrap();
        let pass2 = generate_password(12, settings).unwrap();
        assert_ne!(pass1, pass2, "Passwords should be different on each call");
    }
}
