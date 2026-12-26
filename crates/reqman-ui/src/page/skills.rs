//! The dialog of the skills for coding agents: where the agents look for them
//! in the repository, what lies there, and what to do about it.

// IMP-UI.SKILLS-01: satisfy FDS-AGENT.SKILLINSTALL-01 partial: the dialog of steps 1, 4, 6 and 7; skills.rs beside has its words, and navigator.rs the entry of the menu

use super::icons::{Icon, MarkIcon};
use super::net::{self, Failure};
use super::phrase;
use super::store::store;
use crate::marks::Mark;
use crate::skills::{Deed, outcome, passage, state};
use leptos::prelude::*;
use leptos::task::spawn_local;
use reqman_api::{KeptLines, PutSkills, SkillAgent, SkillPlace, SkillsPut};

#[component]
pub fn SkillsSheet(close: Callback<()>) -> impl IntoView {
    let running = store().now().spec.help.release.clone();
    let places = RwSignal::new(None::<Result<Vec<SkillPlace>, String>>);
    // The last thing done: in which directory, and what came of it.
    let done = RwSignal::new(None::<(String, Result<SkillsPut, String>)>);
    let busy = RwSignal::new(false);
    let other = RwSignal::new(String::new());
    spawn_local(async move {
        let got = net::get("skills").await;
        places.try_set(Some(got.map_err(|e| e.message())));
    });
    let put = move |dir: String, deed: Deed| {
        if dir.trim().is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let wish = PutSkills { dir, update: deed == Deed::Update };
            let got = net::post::<_, SkillsPut>("skills", &wish).await;
            busy.try_set(false);
            if let Ok(put) = &got {
                places.try_set(Some(Ok(put.now.clone())));
                other.try_set(String::new());
            }
            let got = got.map_err(|e| match e {
                Failure::Refused(r) => format!("Nothing is written: {}.", r.message),
                away => away.message(),
            });
            done.try_set(Some((wish.dir, got)));
        });
    };
    let place = move |p: SkillPlace| {
        let (words, deed) = state(&p.state, &running);
        let dir = p.dir.clone();
        let button = deed.map(|deed| {
            view! {
                <button
                    class="button"
                    disabled=move || busy.get()
                    aria-label=format!("{} the skills in {dir}", deed.words())
                    on:click=move |_| put(dir.clone(), deed)
                >
                    {deed.words()}
                </button>
            }
        });
        view! {
            <li class="line">
                <div class="grow">
                    <code>{p.dir}</code>
                    <ul class="agents">{p.agents.into_iter().map(agent).collect_view()}</ul>
                    <div class="second">{words}</div>
                </div>
                {button}
            </li>
        }
    };
    let listed = move || {
        places.get().map(|got| match got {
            Ok(all) => view! { <ul class="places">{all.into_iter().map(place.clone()).collect_view()}</ul> }.into_any(),
            Err(why) => trouble(why),
        })
    };
    view! {
        <h2>"Skills for coding agents"</h2>
        <p>
            "With these skills, an agent such as Claude Code or Codex knows how to read, write, edit and check this \
            specification. reqman writes them into its repository, and commits nothing."
        </p>
        {listed}
        <form on:submit=move |e| {
            e.prevent_default();
            put(other.get_untracked(), Deed::Install);
        }>
            <label for="skills-elsewhere">"Where another agent looks, from the root of the repository"</label>
            <div class="line">
                <input
                    id="skills-elsewhere"
                    class="field grow"
                    placeholder=".tools/skills"
                    autocomplete="off"
                    spellcheck="false"
                    prop:value=move || other.get()
                    on:input=move |e| other.set(event_target_value(&e))
                />
                <button class="button" disabled=move || busy.get() || other.with(|o| o.trim().is_empty())>
                    {Deed::Install.words()}
                </button>
            </div>
        </form>
        <div class="told" role="status">
            {move || done.get().map(|(dir, got)| told(dir, got))}
        </div>
        <p class="quiet">"An agent that is running may have to start again before it finds them."</p>
        <div class="line end">
            <button class="button main" autofocus on:click=move |_| close.run(())>
                "Close"
            </button>
        </div>
    }
}

/// An agent that looks in a directory, marked where the repository holds
/// files of it.
fn agent(a: SkillAgent) -> impl IntoView {
    view! {
        <li class:used=a.used title=a.used.then_some("The repository holds files of this agent")>
            {a.used.then(|| view! { <Icon name="check" /> })}
            {a.title}
            {a.used.then(|| view! { <span class="sr">", used here"</span> })}
        </li>
    }
}

fn trouble(why: String) -> AnyView {
    view! {
        <ul class="problems-here">
            <li class="error">
                <MarkIcon mark=Mark::Breach />
                <span>{why}</span>
            </li>
        </ul>
    }
    .into_any()
}

/// What an installation or an update did in a directory, and what it left
/// there.
fn told(dir: String, got: Result<SkillsPut, String>) -> AnyView {
    let put = match got {
        Ok(put) => put,
        Err(why) => return trouble(why),
    };
    let left = |(what, why): &(String, String)| {
        view! {
            <li>
                <code>{what.clone()}</code>
                {format!(" stays as it is: it {why}.")}
            </li>
        }
    };
    let kept = |k: &KeptLines| {
        let says = if k.theirs.is_empty() { " The release has nothing there." } else { " The release has:" };
        view! {
            <li>
                <code>{k.file.clone()}</code>
                {format!(", {}: your text stays.{says}", passage(k))}
                {(!k.theirs.is_empty()).then(|| view! { <pre>{k.theirs.clone()}</pre> })}
            </li>
        }
    };
    view! {
        <p>
            <code>{dir}</code>
            ": "
            {phrase(&outcome(&put))}
        </p>
        <ul>{put.left.iter().map(left).collect_view()} {put.kept.iter().map(kept).collect_view()}</ul>
    }
    .into_any()
}
