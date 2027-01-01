use leptos::prelude::*;

/// The restaurant's opening days over the 2026 holidays, shown next to the
/// usual opening hours on the home and contact pages. Seasonal: remove it, and
/// its uses, after 2 January 2027.
#[component]
pub fn HolidayNotice(#[prop(optional)] class: &'static str) -> impl IntoView {
    view! {
        <aside
            aria-label="Horaires des fêtes de fin d’année"
            class=format!("border-[1.5px] border-encre bg-creme px-5 py-5 sm:px-7 sm:py-6 {class}")
        >
            <p class="eyebrow text-[0.9375rem] text-piment">"Fêtes de fin d’année"</p>
            <HolidayDates class="mt-3 text-lg leading-snug lg:text-[1.1875rem]" />
        </aside>
    }
}

/// The dates themselves, also used in the announcement modal.
#[component]
pub fn HolidayDates(#[prop(optional)] class: &'static str) -> impl IntoView {
    view! {
        <ul class=format!("flex flex-col gap-2 {class}")>
            <li>
                <strong>"Ouvert exceptionnellement les 24 et 31 décembre"</strong>
                ", uniquement pour le retrait des commandes."
            </li>
            <li>
                <strong>"Fermé"</strong>
                " les 25 et 26 décembre 2026, ainsi que les 1" <sup>"er"</sup> " et 2 janvier 2027."
            </li>
        </ul>
    }
}
