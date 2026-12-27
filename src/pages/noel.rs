use crate::data::noel::{
    get_nouvel_an_courses, Course, Dish, NOUVEL_AN_DEADLINE, NOUVEL_AN_PICKUP, NOUVEL_AN_PRICE,
    NOUVEL_AN_URL, PHONE, PHONE_DISPLAY,
};
use crate::elements::holidays::HolidayNotice;
use crate::pages::menu::{MenuLine, Swash};
use leptos::prelude::*;

/// The holidays to take away: the New Year's Eve menu, when to order and
/// collect it, and the way to the shop.
#[component]
pub fn Noel() -> impl IntoView {
    let phone_href = format!("tel:{PHONE}");
    let fact = "flex flex-col gap-0.5 border-t border-ligne py-3 sm:flex-row sm:items-baseline sm:gap-6";
    let fact_label = "eyebrow shrink-0 text-[0.9375rem] text-lichen sm:w-40";
    let price = "font-serif text-3xl text-piment";
    let see = "lien ml-3 text-lg";
    let when = "block pt-1 text-base text-lichen lg:text-[1.0625rem]";

    view! {
        <main id="contenu">
            <section class="bg-papier">
                <div class="wrap grid items-center gap-14 py-10 lg:grid-cols-[1.6fr_1fr] lg:gap-14 lg:py-10">
                    <div class="flex flex-col gap-4">
                        <p class="eyebrow text-sm text-piment lg:text-base">"À emporter · Fêtes 2026"</p>
                        <h1 class="font-serif text-6xl leading-[0.95] font-normal tracking-[-0.03em] sm:text-7xl lg:text-[6rem]">
                            "Les fêtes " <em class="text-piment">"à emporter"</em>
                        </h1>
                        <Swash class="w-56 lg:w-[18.75rem]" />
                        <p class="max-w-[34rem] font-serif text-2xl leading-snug lg:text-[1.875rem]">
                            "Un menu festif pour célébrer la nouvelle année, fait maison avec amour\u{a0}!"
                        </p>
                        <dl class="mt-2 border-b border-ligne text-xl lg:text-[1.3125rem]">
                            <div class=fact>
                                <dt class=fact_label>"Menu du 31 décembre"</dt>
                                <dd>
                                    <span class=price>{NOUVEL_AN_PRICE}</span>
                                    <a class=see href="#nouvel-an">"Voir le menu"</a>
                                    <span class=when>"Commandes jusqu’au " {NOUVEL_AN_DEADLINE} " · retrait le 31 décembre"</span>
                                </dd>
                            </div>
                        </dl>
                        <div class="flex flex-wrap gap-4 pt-2">
                            <a class="btn btn-piment" href=NOUVEL_AN_URL>
                                <span>"Commander" <span class="max-sm:sr-only">" le menu du 31"</span></span> <span aria-hidden="true">"→"</span>
                            </a>
                            <a class="btn btn-contour tracking-wide" href=phone_href>
                                <span class="sr-only">"Appeler le "</span>{PHONE_DISPLAY}
                            </a>
                        </div>
                    </div>
                    <HolidayNotice />
                </div>
            </section>

            <section id="nouvel-an" aria-labelledby="nouvel-an-titre" class="bg-papier">
                <div class="wrap pt-2 pb-20 lg:pb-24">
                    <div class="ardoise on-ardoise flex flex-col gap-10 px-6 py-10 sm:px-12 sm:py-14 lg:gap-14 lg:px-18 lg:pt-18 lg:pb-20">
                        <div class="flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
                            <h2 id="nouvel-an-titre" class="font-serif text-4xl leading-none font-normal italic sm:text-5xl lg:text-7xl">
                                "Menu du " <span class="text-curcuma-clair">"31 décembre"</span>
                            </h2>
                            <p class="max-w-[24rem] font-serif text-xl leading-snug text-craie-douce italic lg:text-right lg:text-2xl">
                                "Une soirée gourmande pour célébrer la nouvelle année !"
                            </p>
                        </div>
                        <div class="grid grid-cols-1 gap-x-18 gap-y-12 lg:grid-cols-2 lg:gap-y-16">
                            {get_nouvel_an_courses().into_iter().map(|course| view! { <CourseBlock course /> }).collect_view()}
                        </div>
                        <div class="flex flex-col gap-6 border-t border-craie/25 pt-8 lg:flex-row lg:items-end lg:justify-between lg:gap-12 lg:pt-10">
                            <div class="flex min-w-0 flex-1 flex-col gap-3">
                                <MenuLine
                                    name="Le menu complet, à emporter".to_string()
                                    price=NOUVEL_AN_PRICE.to_string()
                                    class="font-serif text-2xl leading-tight sm:text-3xl lg:text-[2.375rem]"
                                    price_class="text-curcuma-clair"
                                />
                                <p class="text-lg text-craie-douce">
                                    <span aria-hidden="true"><Vegan /> " végane · "</span>
                                    "Tous nos plats sont faits maison."
                                </p>
                                <p class="text-lg text-craie">
                                    "Commandes jusqu’au " <strong>{NOUVEL_AN_DEADLINE}</strong>
                                    " · retrait au restaurant, " <strong>{NOUVEL_AN_PICKUP}</strong>
                                </p>
                            </div>
                            <a class="btn btn-piment self-start lg:self-auto" href=NOUVEL_AN_URL>
                                <span>"Commander" <span class="max-sm:sr-only">" le menu du 31"</span></span> <span aria-hidden="true">"→"</span>
                            </a>
                        </div>
                    </div>
                </div>
            </section>
        </main>
    }
}

/// A course of a menu: its dish, or the dishes to choose from with "ou"
/// between them.
#[component]
fn CourseBlock(course: Course) -> impl IntoView {
    let count = course.choices.len();
    view! {
        <div class="flex flex-col gap-4">
            <h3 class="border-b border-craie/25 pb-3 font-serif text-3xl leading-tight text-curcuma-clair italic lg:text-[2.375rem]">
                {course.title}
            </h3>
            {course.choices.into_iter().enumerate().map(|(i, dish)| view! {
                <Choice dish />
                {(i + 1 < count).then(|| view! {
                    <p aria-hidden="true" class="flex items-center gap-4 font-serif text-xl text-craie-douce italic">
                        <span class="h-px w-8 bg-craie/30"></span>"ou"<span class="h-px w-8 bg-craie/30"></span>
                    </p>
                    <p class="sr-only">"ou"</p>
                })}
            }).collect_view()}
        </div>
    }
}

/// A dish of a course.
#[component]
fn Choice(dish: Dish) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1">
            <p class="font-serif text-2xl leading-snug lg:text-[1.75rem]">
                {dish.name} {dish.is_vegan.then(|| view! { " " <Vegan /> })}
            </p>
            <p class="text-lg leading-relaxed text-craie-douce lg:text-[1.1875rem]">{dish.description}</p>
        </div>
    }
}

/// The "V" mark of a vegan dish, as on the poster.
#[component]
fn Vegan() -> impl IntoView {
    view! {
        <span class="inline-flex size-7 translate-y-[-0.15em] items-center justify-center rounded-full bg-curcuma align-middle font-sans text-sm font-bold text-encre not-italic" title="Végane">
            <span aria-hidden="true">"V"</span>
            <span class="sr-only">"(végane)"</span>
        </span>
    }
}
