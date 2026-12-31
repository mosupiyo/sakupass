use crate::generator::{
    CharacterOptions, GenerateError, MAX_LENGTH, MIN_LENGTH, Mode, generate_password,
};
use leptos::prelude::*;
use std::time::Duration;
use web_sys::js_sys::Reflect;

#[derive(Clone, Copy)]
struct Settings {
    uppercase: RwSignal<bool>,
    lowercase: RwSignal<bool>,
    numbers: RwSignal<bool>,
    symbols: RwSignal<bool>,
    fully_random: RwSignal<bool>,
}

impl Settings {
    fn mode(self) -> Mode {
        if self.fully_random.get() {
            Mode::FullyRandom
        } else {
            Mode::Required(CharacterOptions {
                uppercase: self.uppercase.get(),
                lowercase: self.lowercase.get(),
                numbers: self.numbers.get(),
                symbols: self.symbols.get(),
            })
        }
    }

    fn invalid(self) -> bool {
        self.mode() == Mode::Required(CharacterOptions::default())
    }
}

#[derive(Clone)]
enum Generation {
    Pending,
    Ready(String),
    Unavailable,
}

#[component]
pub fn App() -> impl IntoView {
    let length = RwSignal::new(12usize);
    let settings = Settings {
        uppercase: RwSignal::new(CharacterOptions::ALL.uppercase),
        lowercase: RwSignal::new(CharacterOptions::ALL.lowercase),
        numbers: RwSignal::new(CharacterOptions::ALL.numbers),
        symbols: RwSignal::new(CharacterOptions::ALL.symbols),
        fully_random: RwSignal::new(false),
    };
    let generate = move || match untrack(|| generate_password(length.get(), settings.mode())) {
        Ok(password) => Generation::Ready(password),
        Err(GenerateError::InvalidSettings) => Generation::Pending,
        Err(GenerateError::RandomnessUnavailable) => Generation::Unavailable,
    };
    let value = RwSignal::new(generate());
    Effect::watch(
        move || (length.get(), settings.mode()),
        move |_, _, _| value.set(Generation::Pending),
        false,
    );

    view! {
        <main>
            <h1><img src="mark.svg" alt="" width="36" height="36"/>"SakuPass"</h1>
            <PasswordDisplay value/>
            <section class="settings" aria-label="生成設定">
                <LengthSlider length/>
                <GenerationSettings settings/>
            </section>
            <button class="generate" disabled=move || settings.invalid() on:click=move |_| {
                value.set(generate());
                window().scroll_to_with_x_and_y(0.0, 0.0);
            }>
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M20.5 10a8.7 8.7 0 0 0-15-4L3 9m0-6v6h6M3.5 14a8.7 8.7 0 0 0 15 4l2.5-3m0 6v-6h-6"/>
                </svg>
                "パスワードを生成"
            </button>
        </main>
    }
}

#[component]
fn LengthSlider(length: RwSignal<usize>) -> impl IntoView {
    let position = move || {
        let ratio = (length.get() - MIN_LENGTH) as f64 / (MAX_LENGTH - MIN_LENGTH) as f64;
        format!("{}%", ratio * 100.0)
    };

    view! {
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
    }
}

#[component]
fn GenerationSettings(settings: Settings) -> impl IntoView {
    let Settings {
        uppercase,
        lowercase,
        numbers,
        symbols,
        fully_random,
    } = settings;
    let no_selection = move || settings.invalid();
    view! {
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
    }
}

#[component]
fn PasswordDisplay(value: RwSignal<Generation>) -> impl IntoView {
    let empty = move || value.with(|v| !matches!(v, Generation::Ready(_)));
    let copy_label = RwSignal::new("コピー");
    // 古いコピー処理やタイマーが新しい結果の表示を書き換えないようにする。
    let revision = RwSignal::new(0u64);
    Effect::new(move |_| {
        value.track();
        revision.update(|n| *n += 1);
        copy_label.set("コピー");
    });
    let copy = move |_| {
        let Generation::Ready(password) = value.get_untracked() else {
            return;
        };
        revision.update(|n| *n += 1);
        let id = revision.get_untracked();
        let navigator = window().navigator();
        let available = window().is_secure_context()
            && Reflect::get(&navigator, &"clipboard".into()).is_ok_and(|c| c.is_object())
            && Reflect::get(&navigator.clipboard(), &"writeText".into())
                .is_ok_and(|f| f.is_function());
        if !available {
            copy_label.set("長押しでコピーしてください");
            return;
        }
        copy_label.set("コピー中");
        let request = navigator.clipboard().write_text(&password);
        leptos::task::spawn_local(async move {
            let result = wasm_bindgen_futures::JsFuture::from(request).await;
            if revision.try_get_untracked() != Some(id) {
                return;
            }
            if result.is_err() {
                copy_label.set("長押しでコピーしてください");
                return;
            }
            copy_label.set("コピーしました");
            set_timeout(
                move || {
                    if revision.try_get_untracked() == Some(id) {
                        copy_label.set("コピー");
                    }
                },
                Duration::from_secs(2),
            );
        });
    };

    view! {
        <section class="result" aria-label="生成結果">
            <h2>"パスワード"</h2>
            <p class="password" class:empty=empty aria-live="off" dir="ltr"
                class:long=move || { value.with(|v| matches!(v, Generation::Ready(p) if p.len() > 14)) }>
                {move || match value.get() {
                    Generation::Ready(password) => password,
                    Generation::Pending => "生成ボタンを押してください".into(),
                    Generation::Unavailable => String::new(),
                }}
                <span role="alert">{move || value.with(|v| if matches!(v, Generation::Unavailable) {
                    "乱数を取得できませんでした。もう一度生成してください。"
                } else { "" })}</span>
            </p>
            <button class="copy" disabled=empty on:click=copy aria-live="polite">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                    <rect x="8" y="8" width="13" height="13" rx="3"/>
                    <path d="M15 5a2 2 0 0 0-2-2H6a3 3 0 0 0-3 3v7a2 2 0 0 0 2 2"/>
                </svg>
                {copy_label}
            </button>
        </section>
    }
}
