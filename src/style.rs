//! The stylesheet of the site, mobile first: phones get the base rules, larger screens
//! the `min-width` media queries. Nothing may scroll sideways, and every animation stops
//! with "reduce motion" or the Animations switch (`html.calm`).

pub const CSS: &str = r#"
:root{
  --bg:#06191a;--bg-2:#0a2523;--bg-3:#0f302c;
  --surface:rgba(255,255,255,.06);--surface-2:rgba(255,255,255,.1);--line:rgba(255,255,255,.13);
  --text:#f3f8f1;--muted:#bdd0c8;--dim:#93aba3;
  --fern:#6fe09a;--fern-2:#2f9d63;--sun:#ffcf6e;--coral:#ff8a72;--sky:#7cc7ff;--lilac:#c4b2ff;
  --radius:1.5rem;--radius-sm:1rem;
  --font:ui-rounded,"SF Pro Rounded","Nunito","Segoe UI Variable Display",system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;
  --ease:cubic-bezier(.22,1,.36,1);--spring:cubic-bezier(.34,1.56,.64,1);
  --bar:min(4.5rem,72px);
  color-scheme:dark;
}
*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%;text-size-adjust:100%;overflow-x:clip;scroll-behavior:smooth;scroll-padding-top:5rem;background:var(--bg)}
body{margin:0;min-height:100vh;overflow-x:clip;max-width:100%;font-family:var(--font);font-size:1.0625rem;line-height:1.6;color:var(--text);background:radial-gradient(120% 60% at 50% 0%,#0e3a33 0%,var(--bg) 60%) no-repeat,var(--bg);padding-bottom:calc(var(--bar) + env(safe-area-inset-bottom));-webkit-font-smoothing:antialiased;overflow-wrap:break-word}
img,svg{max-width:100%}
a{color:inherit}
h1,h2,h3,h4{line-height:1.15;margin:0;font-weight:800;letter-spacing:-.01em;text-wrap:balance}
p{margin:0;text-wrap:pretty}
ul,ol{margin:0;padding:0;list-style:none}
button{font:inherit;color:inherit}
:focus-visible{outline:3px solid var(--sun);outline-offset:3px;border-radius:.5rem}
.icon{width:1.5rem;height:1.5rem;flex:none;display:block}
.wrap{width:min(100% - 2rem,72rem);margin-inline:auto}
.sr-only{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}
.skip{position:fixed;left:1rem;top:0;max-width:calc(100% - 2rem);transform:translateY(calc(-100% - 1rem));z-index:100;padding:.75rem 1.25rem;border-radius:999px;background:var(--sun);color:#1b2430;font-weight:800;text-decoration:none;transition:transform .3s var(--ease)}
.skip:focus{transform:translateY(1rem)}

/* ---------- Progress & header ---------- */
.progress{position:fixed;inset:0 0 auto 0;height:4px;z-index:60;transform-origin:0 50%;transform:scaleX(var(--scroll,0));background:linear-gradient(90deg,var(--fern),var(--sun),var(--coral));pointer-events:none}
.top{position:sticky;top:0;z-index:50;padding-top:env(safe-area-inset-top);backdrop-filter:blur(14px) saturate(1.4);-webkit-backdrop-filter:blur(14px) saturate(1.4);background:rgba(6,25,26,.72);border-bottom:1px solid transparent;transition:border-color .3s,background .3s}
.scrolled .top{border-bottom-color:var(--line);background:rgba(6,25,26,.88)}
.top__in{display:flex;align-items:center;gap:.75rem;min-height:4rem;min-width:0}
.brand{display:inline-flex;align-items:center;gap:.6rem;text-decoration:none;font-weight:900;font-size:1.35rem;letter-spacing:.12em;min-height:48px;margin-right:auto}
.brand .logo{width:2.5rem;height:2.5rem;padding:.35rem;border-radius:.8rem;color:#b8f5a8;background:linear-gradient(135deg,#1f6152,#0a2420);box-shadow:0 6px 18px -6px rgba(0,0,0,.6),inset 0 0 0 1px rgba(255,255,255,.08)}
.logo__spiral{stroke-dasharray:1;stroke-dashoffset:0;animation:draw 2.4s var(--ease) both}
.logo__seed{transform-box:fill-box;transform-origin:center;animation:seed 2.4s var(--spring) both}
.brand:hover .logo{animation:spin 1.2s var(--ease)}
.nav{display:none}
.langs{display:none;gap:.25rem;padding:.25rem;border-radius:999px;background:var(--surface);border:1px solid var(--line)}
.langs a{display:grid;place-items:center;min-width:2.75rem;min-height:2.5rem;border-radius:999px;text-decoration:none;font-weight:800;font-size:.85rem;text-transform:uppercase;color:var(--muted)}
.langs a[aria-current]{background:var(--fern);color:#08231b}
.calm-btn{display:inline-flex;align-items:center;gap:.5rem;min-height:48px;min-width:48px;justify-content:center;padding:.5rem .9rem;border-radius:999px;border:1px solid var(--line);background:var(--surface);cursor:pointer;font-weight:700;font-size:.9rem;transition:background .25s,transform .25s var(--spring)}
.calm-btn:hover{background:var(--surface-2)}
.calm-btn:active{transform:scale(.94)}
.calm-btn .icon{width:1.25rem;height:1.25rem}
.calm-btn__label{display:none}
.calm-btn__icon--play,.calm-btn[aria-pressed="true"] .calm-btn__icon--pause{display:none}
.calm-btn[aria-pressed="true"] .calm-btn__icon--play{display:block}
.calm-btn[aria-pressed="true"]{background:var(--sun);color:#1b2430;border-color:var(--sun)}
.top .soon{display:none}

/* ---------- Bottom bar (one thumb) ---------- */
.bar{position:fixed;left:0;right:0;bottom:0;z-index:55;display:flex;gap:.25rem;padding:.4rem .5rem calc(.4rem + env(safe-area-inset-bottom));background:rgba(8,30,29,.9);backdrop-filter:blur(16px) saturate(1.5);-webkit-backdrop-filter:blur(16px) saturate(1.5);border-top:1px solid var(--line)}
.bar a,.bar button{flex:1 1 auto;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:.15rem;min-height:min(3.6rem,57.6px);min-width:0;padding:.25rem;border:0;border-radius:1rem;background:none;text-decoration:none;font-size:min(.72rem,11.52px);font-weight:700;color:var(--muted);cursor:pointer;transition:background .2s,color .2s,transform .25s var(--spring)}
.bar span{max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.bar a:active,.bar button:active{transform:scale(.92)}
.bar a:hover,.bar button:hover{color:var(--text);background:var(--surface)}
.bar .icon{width:min(1.6rem,25.6px);height:min(1.6rem,25.6px)}
.bar__menu{color:var(--text)!important}
.bar__menu .icon{color:var(--fern)}

/* ---------- Menu sheet (popover) ---------- */
.sheet{position:fixed;inset:auto 0 0 0;margin:0;width:100%;max-width:100%;max-height:88vh;overflow:auto;border:0;border-radius:1.75rem 1.75rem 0 0;padding:1.25rem 1rem calc(1.25rem + env(safe-area-inset-bottom));background:linear-gradient(180deg,#123b35,#0a2523);color:var(--text);box-shadow:0 -20px 60px rgba(0,0,0,.5);transition:transform .45s var(--ease),opacity .3s,display .45s allow-discrete,overlay .45s allow-discrete;transform:translateY(100%);opacity:0}
.sheet:popover-open{transform:none;opacity:1}
@starting-style{.sheet:popover-open{transform:translateY(100%);opacity:0}}
.sheet::backdrop{background:rgba(2,10,10,.6);backdrop-filter:blur(4px)}
.sheet__head{display:flex;align-items:center;justify-content:space-between;gap:1rem;margin-bottom:1rem}
.sheet__head strong{font-size:1.25rem}
.sheet__close{display:grid;place-items:center;width:48px;height:48px;border-radius:50%;border:1px solid var(--line);background:var(--surface);cursor:pointer}
.sheet nav ul{display:grid;gap:.35rem}
.sheet nav a{display:flex;align-items:center;gap:.85rem;min-height:3.25rem;padding:.5rem 1rem;border-radius:1rem;text-decoration:none;font-weight:700;font-size:1.1rem;background:var(--surface);transition:background .2s,transform .3s var(--spring)}
.sheet nav a:hover{background:var(--surface-2);transform:translateX(4px)}
.sheet nav .icon{color:var(--fern)}
.sheet__langs{display:grid;grid-template-columns:repeat(3,1fr);gap:.5rem;margin-top:1.25rem}
.sheet__langs a{display:grid;place-items:center;min-height:3rem;border-radius:1rem;border:1px solid var(--line);text-decoration:none;font-weight:800}
.sheet__langs a[aria-current]{background:var(--fern);color:#08231b;border-color:var(--fern)}
.sheet:popover-open li{animation:rise .5s var(--ease) both;animation-delay:calc(var(--i,0) * 45ms + .1s)}

/* ---------- Buttons ---------- */
.btn{position:relative;isolation:isolate;display:inline-flex;align-items:center;justify-content:center;gap:.6rem;min-height:3.5rem;padding:.85rem 1.5rem;border-radius:999px;border:0;font-weight:800;font-size:1.05rem;text-decoration:none;cursor:pointer;overflow:hidden;transition:transform .35s var(--spring),box-shadow .35s,filter .2s;-webkit-tap-highlight-color:transparent}
.btn .icon{width:1.35rem;height:1.35rem}
.btn::after{content:"";position:absolute;inset:0;z-index:-1;background:linear-gradient(110deg,transparent 30%,rgba(255,255,255,.45) 50%,transparent 70%);transform:translateX(-120%);transition:transform .8s var(--ease)}
.btn:hover::after{transform:translateX(120%)}
.btn:hover{transform:translateY(-3px)}
.btn:active{transform:scale(.95)}
.btn[disabled]{filter:grayscale(.8) brightness(.75);cursor:not-allowed;transform:none}
.btn--fern{background:linear-gradient(135deg,#8af0ad,var(--fern) 45%,#3cbf77);color:#06231a;box-shadow:0 10px 30px -10px rgba(111,224,154,.7)}
.btn--sun{background:linear-gradient(135deg,#ffe29b,var(--sun) 50%,#ffab4a);color:#2a1a05;box-shadow:0 10px 30px -10px rgba(255,207,110,.7)}
.btn--ghost{background:var(--surface);color:var(--text);border:1px solid var(--line)}
.btn--ghost:hover{background:var(--surface-2)}
.btn--fern:not([disabled]){animation:breathe 3.2s ease-in-out infinite}

/* ---------- Hero ---------- */
.hero{position:relative;isolation:isolate;overflow:clip;min-height:calc(100svh - 4rem);display:flex;flex-direction:column;justify-content:flex-start;padding:2.5rem 0 0;background:linear-gradient(180deg,#0a2a3a 0%,#12403f 45%,#1d5c4b 75%,#134236 100%)}
.hero::before{content:"";position:absolute;inset:-20% -10% auto;height:120%;z-index:-2;background:radial-gradient(40% 30% at 70% 20%,rgba(255,207,110,.35),transparent 70%),radial-gradient(50% 40% at 20% 10%,rgba(124,199,255,.25),transparent 70%);animation:skyshift 18s ease-in-out infinite alternate}
.sun{position:absolute;z-index:-1;top:6%;right:-6%;width:clamp(9rem,40vw,20rem);aspect-ratio:1;border-radius:50%;background:radial-gradient(circle at 40% 40%,#fff3c4,#ffcf6e 45%,#ff9f5a 75%);box-shadow:0 0 80px 30px rgba(255,190,100,.35);animation:sun 8s ease-in-out infinite}
.sun::after{content:"";position:absolute;inset:-25%;border-radius:50%;background:repeating-conic-gradient(from 0deg,rgba(255,220,150,.16) 0 6deg,transparent 6deg 18deg);mask:radial-gradient(circle,transparent 42%,#000 44%,transparent 72%);-webkit-mask:radial-gradient(circle,transparent 42%,#000 44%,transparent 72%);animation:spin 60s linear infinite}
.clouds{position:absolute;inset:0;z-index:-1;pointer-events:none}
.cloud{position:absolute;left:0;width:var(--w,8rem);height:calc(var(--w,8rem) * .32);border-radius:999px;background:rgba(240,250,255,.14);filter:blur(1px);animation:drift var(--t,40s) linear infinite;animation-delay:var(--d,0s)}
.cloud::before,.cloud::after{content:"";position:absolute;border-radius:50%;background:inherit}
.cloud::before{width:45%;height:140%;left:18%;bottom:20%}
.cloud::after{width:35%;height:110%;left:48%;bottom:30%}
.fireflies{position:absolute;inset:0;z-index:1;pointer-events:none}
.firefly{position:absolute;width:6px;height:6px;border-radius:50%;background:#fff3a8;box-shadow:0 0 10px 3px rgba(255,230,120,.8);opacity:0;animation:firefly var(--t,7s) ease-in-out infinite;animation-delay:var(--d,0s)}
.scene{position:absolute;left:0;right:0;bottom:0;width:100%;height:max(58%,75vw);z-index:0;display:block;pointer-events:none}
.float{animation:float 6s ease-in-out infinite}
.float--slow{animation-duration:9s;animation-delay:-3s}
.fall{animation:fall 1.4s linear infinite}
.fern{stroke-dasharray:1;animation:unfurl 3s var(--ease) both}
.fern--1{animation-delay:.3s}.fern--2{animation-delay:.6s}.fern--3{animation-delay:.9s}.fern--4{animation-delay:1.2s}
.ferns{animation:sway 5s ease-in-out infinite;transform-origin:50% 100%;transform-box:fill-box}
.hero__in{position:relative;z-index:2;text-align:center;display:flex;flex-direction:column;align-items:center;gap:1.1rem}
.pill{display:inline-flex;align-items:center;max-width:100%;overflow-wrap:anywhere;gap:.5rem;padding:.45rem .9rem;border-radius:999px;background:rgba(255,255,255,.1);border:1px solid var(--line);font-weight:700;font-size:.85rem;color:var(--text);backdrop-filter:blur(6px)}
.pill__dot{width:.55rem;height:.55rem;border-radius:50%;background:var(--fern);box-shadow:0 0 0 0 rgba(111,224,154,.7);animation:ping 2s infinite}
.title{font-size:clamp(4.2rem,24vw,10rem);font-weight:900;letter-spacing:.06em;line-height:.9;display:flex;justify-content:center;filter:drop-shadow(0 10px 30px rgba(0,0,0,.35))}
.title span{display:inline-block;background:linear-gradient(180deg,#fff,#d7ffd9 40%,var(--fern) 100%);-webkit-background-clip:text;background-clip:text;color:transparent;animation:letter 1s var(--spring) both,wiggle 6s ease-in-out infinite;animation-delay:calc(var(--i) * 120ms + .2s),calc(var(--i) * 300ms + 2s)}
.tagline{font-size:clamp(1.35rem,5.6vw,2.2rem);font-weight:800;max-width:22ch;animation:rise .9s var(--ease) .7s both}
.hero__text{max-width:38rem;color:var(--muted);font-size:1.05rem;animation:rise .9s var(--ease) .85s both}
.hero__cta{display:grid;gap:.75rem;width:100%;max-width:26rem;margin-top:.5rem;animation:rise .9s var(--ease) 1s both}
.buddies{position:relative;z-index:2;display:flex;justify-content:center;align-items:flex-end;gap:.5rem;margin-top:auto;padding-top:2rem;height:9rem}
.buddy{width:5.5rem;height:5.5rem;animation:hop 2.8s var(--ease) infinite;animation-delay:var(--d,0s)}
.buddy--lumi{width:4rem;height:4rem;align-self:flex-start;animation:fly 7s ease-in-out infinite}
.scroll-cue{position:relative;z-index:2;display:flex;flex-direction:column;align-items:center;gap:.25rem;margin:.5rem auto 1rem;font-size:.8rem;font-weight:700;color:var(--muted);text-decoration:none;min-height:48px}
.scroll-cue .icon{animation:nudge 1.6s ease-in-out infinite}

/* ---------- Stats ---------- */
.stats{margin-top:-1px;padding:1.25rem 0;background:#134236}
.stats__grid{display:grid;grid-template-columns:repeat(2,1fr);gap:.75rem}
.stat{padding:1rem;border-radius:var(--radius-sm);background:rgba(0,0,0,.18);border:1px solid var(--line);text-align:center}
.stat__value{display:block;font-size:2.6rem;font-weight:900;line-height:1;background:linear-gradient(135deg,var(--sun),var(--coral));-webkit-background-clip:text;background-clip:text;color:transparent}
.stat__label{display:block;margin-top:.35rem;font-size:.88rem;color:var(--muted);line-height:1.35}

/* ---------- Marquee ---------- */
.marquee{overflow:hidden;padding:1rem 0;background:linear-gradient(90deg,var(--fern),#9be7c0,var(--sun));color:#08231b;-webkit-mask:linear-gradient(90deg,transparent,#000 8%,#000 92%,transparent);mask:linear-gradient(90deg,transparent,#000 8%,#000 92%,transparent)}
.marquee__track{display:flex;width:max-content;animation:marquee 28s linear infinite}
.marquee__track span{display:inline-flex;align-items:center;gap:1rem;padding-right:1rem;font-weight:900;font-size:1.15rem;text-transform:uppercase;letter-spacing:.06em;white-space:nowrap}
.marquee__track span::after{content:"";width:.6rem;height:.6rem;border-radius:50%;background:currentColor;opacity:.5}

/* ---------- Sections ---------- */
.section{position:relative;padding:4.5rem 0;overflow:clip}
.section--alt{background:linear-gradient(180deg,var(--bg-2),var(--bg))}
.head{display:grid;gap:.85rem;margin-bottom:2.25rem;max-width:44rem}
.head--center{text-align:center;margin-inline:auto;justify-items:center}
.eyebrow{display:inline-flex;align-items:center;gap:.5rem;width:fit-content;padding:.35rem .85rem;border-radius:999px;background:rgba(111,224,154,.12);color:var(--fern);font-weight:800;font-size:.82rem;text-transform:uppercase;letter-spacing:.08em}
.eyebrow b{display:grid;place-items:center;width:1.5rem;height:1.5rem;border-radius:50%;background:var(--fern);color:#06231a;font-size:.75rem}
.h2{font-size:clamp(1.9rem,7.5vw,3.4rem)}
.grad{background:linear-gradient(120deg,#fff 10%,var(--fern) 45%,var(--sun) 75%,var(--coral));background-size:220% 100%;-webkit-background-clip:text;background-clip:text;color:transparent;animation:shimmer 7s ease-in-out infinite alternate}
.lead{color:var(--muted);font-size:1.1rem}

.grid{display:grid;gap:1rem;grid-template-columns:1fr}
.card{position:relative;overflow:hidden;padding:1.5rem;border-radius:var(--radius);background:linear-gradient(160deg,rgba(255,255,255,.08),rgba(255,255,255,.03));border:1px solid var(--line);transition:transform .45s var(--spring),border-color .3s,box-shadow .45s}
.card::before{content:"";position:absolute;inset:-1px;border-radius:inherit;padding:1px;background:conic-gradient(from var(--a,0deg),transparent 0 70%,var(--fern) 80%,var(--sun) 90%,transparent);-webkit-mask:linear-gradient(#000 0 0) content-box,linear-gradient(#000 0 0);-webkit-mask-composite:xor;mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);opacity:0;transition:opacity .4s}
.card:hover{transform:translateY(-6px);border-color:rgba(111,224,154,.4);box-shadow:0 24px 50px -24px rgba(0,0,0,.7)}
.card:hover::before{opacity:1;animation:border-spin 3s linear infinite}
.card h3{font-size:1.25rem;margin:.9rem 0 .4rem}
.card p{color:var(--muted)}
.bubble{display:grid;place-items:center;width:3.25rem;height:3.25rem;border-radius:1rem;background:linear-gradient(135deg,rgba(111,224,154,.25),rgba(124,199,255,.2));color:var(--fern);transition:transform .5s var(--spring)}
.card:hover .bubble{transform:rotate(-8deg) scale(1.12)}
.bubble--sun{background:linear-gradient(135deg,rgba(255,207,110,.3),rgba(255,138,114,.2));color:var(--sun)}
.bubble--sky{background:linear-gradient(135deg,rgba(124,199,255,.3),rgba(196,178,255,.2));color:var(--sky)}
.bubble--lilac{background:linear-gradient(135deg,rgba(196,178,255,.3),rgba(255,138,114,.15));color:var(--lilac)}
.bubble .icon{width:1.65rem;height:1.65rem}
.card:hover .bubble .icon{animation:jiggle .6s var(--ease)}

/* ---------- Koru quote ---------- */
.quote{display:grid;gap:1.25rem;align-items:center;margin-top:2.5rem;padding:1.75rem;border-radius:var(--radius);background:radial-gradient(80% 120% at 0% 0%,rgba(111,224,154,.18),transparent 60%),var(--surface);border:1px solid var(--line)}
.quote .logo{width:6rem;height:6rem;color:var(--fern);animation:breathe-rot 8s ease-in-out infinite}
.quote blockquote{margin:0;font-size:1.2rem;font-weight:700;line-height:1.5}

/* ---------- Creatures ---------- */
.creatures{display:grid;gap:.85rem;grid-template-columns:repeat(auto-fill,minmax(min(100%,9.5rem),1fr))}
.creature{display:flex;flex-direction:column;align-items:center;text-align:center;padding:1.1rem .85rem 1.25rem;border-radius:var(--radius);background:radial-gradient(90% 70% at 50% 25%,color-mix(in srgb,var(--c) 30%,transparent),transparent 70%),var(--surface);border:1px solid var(--line);transition:transform .45s var(--spring)}
.creature:hover{transform:translateY(-8px) rotate(-1.5deg)}
.creature .cr{width:100%;max-width:8.5rem;height:auto;aspect-ratio:1}
.creature h3{font-size:1.2rem;margin-top:.25rem}
.chip{display:inline-block;margin:.4rem 0 .5rem;padding:.2rem .7rem;border-radius:999px;font-size:.75rem;font-weight:800;text-transform:uppercase;letter-spacing:.06em;background:color-mix(in srgb,var(--c) 25%,transparent);color:color-mix(in srgb,var(--c) 70%,#fff)}
.creature p{font-size:.92rem;color:var(--muted);line-height:1.45}

/* Creature parts */
.cr{overflow:visible}
.cr__all{animation:breathe-y 3.4s ease-in-out infinite;transform-box:fill-box;transform-origin:50% 100%}
.cr__eye{transform-box:fill-box;transform-origin:center;animation:blink 5s infinite}
.cr__eye+.cr__eye{animation-delay:.05s}
.cr__shadow{transform-box:fill-box;transform-origin:center;animation:shadow 3.4s ease-in-out infinite}
.cr__tail{transform-box:fill-box;transform-origin:0% 100%;animation:wag 1.8s ease-in-out infinite}
.cr__ear{transform-box:fill-box;transform-origin:100% 100%;animation:ear 3s ease-in-out infinite}
.cr__ear--r{transform-origin:0% 100%;animation-delay:-1.5s}
.cr__leaf{transform-box:fill-box;transform-origin:50% 100%;animation:sway 2.6s ease-in-out infinite}
.cr__leaf--2{animation-delay:-.8s}.cr__leaf--3{animation-delay:-1.6s}
.cr__glow{transform-box:fill-box;transform-origin:center;animation:glow 2.2s ease-in-out infinite}
.cr__wing{transform-box:fill-box;transform-origin:100% 50%;animation:flap .5s ease-in-out infinite alternate}
.cr__wing--r{transform-origin:0% 50%}
.cr__flame{transform-box:fill-box;transform-origin:50% 100%;animation:flicker .9s ease-in-out infinite alternate}
.cr__flame--2{animation-duration:.6s}
.cr__fin{transform-box:fill-box;transform-origin:100% 0%;animation:flap 1.2s ease-in-out infinite alternate}
.cr__fin--r{transform-origin:0% 0%}
.cr__bubble{transform-box:fill-box;transform-origin:center;animation:bubble 3s ease-in infinite}
.cr__bubble--2{animation-delay:-1.4s}
.cr__z{animation:zz 3s ease-in infinite}
.cr__z--2{animation-delay:-1.5s}
.cr__sleep{animation:snore 3s ease-in-out infinite;transform-box:fill-box;transform-origin:center}

/* ---------- Companion ---------- */
.companion{display:grid;gap:1.25rem;margin-top:2rem;padding:1.5rem;border-radius:calc(var(--radius) + .5rem);background:radial-gradient(70% 60% at 50% 30%,rgba(111,224,154,.22),transparent 70%),linear-gradient(160deg,#12403a,#0b2723);border:1px solid rgba(111,224,154,.35)}
.companion__stage{position:relative;display:grid;place-items:center;min-height:15rem}
.companion__halo{position:absolute;width:13rem;height:13rem;border-radius:50%;background:radial-gradient(circle,rgba(255,207,110,.35),transparent 65%);animation:glow 3s ease-in-out infinite}
.companion__creature{position:relative;width:14rem;max-width:80%}
.companion__creature .cr{width:100%;height:auto;display:block}
.companion__creature[data-evolve]:not([data-evolve="0"]) .cr{animation:evolve 1s var(--spring)}
.companion__hearts{position:absolute;inset:0;pointer-events:none}
.heart{position:absolute;left:50%;top:45%;color:var(--coral);opacity:0;animation:heart 1.1s var(--ease) both;animation-delay:calc(var(--i) * 70ms)}
.heart .icon{width:1.6rem;height:1.6rem;fill:var(--coral)}
.heart:nth-child(1){--x:-70px}.heart:nth-child(2){--x:-35px}.heart:nth-child(3){--x:0px}.heart:nth-child(4){--x:35px}.heart:nth-child(5){--x:70px}
.companion__info{display:grid;gap:1rem}
.companion__name{display:flex;flex-wrap:wrap;align-items:baseline;gap:.5rem 1rem;font-size:1.5rem}
.companion__mood{font-size:1rem;color:var(--sun);font-weight:700}
.meter{display:grid;gap:.4rem}
.meter__label{font-weight:700;color:var(--muted);font-size:.95rem}
.meter__track{height:.9rem;border-radius:999px;background:rgba(0,0,0,.3);overflow:hidden;border:1px solid var(--line)}
.meter__fill{height:100%;width:0;border-radius:inherit;background:linear-gradient(90deg,var(--fern),var(--sun));background-size:200% 100%;animation:shimmer 2s linear infinite;transition:width .5s var(--spring)}
.companion__actions{display:grid;grid-template-columns:1fr 1fr;gap:.75rem}
.companion__actions .btn{padding-inline:.75rem;font-size:1rem;min-height:3.75rem}

/* ---------- 3D gallery ---------- */
.gallery{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.85rem}
.shot{margin:0;display:grid;gap:.45rem;text-align:center}
.shot img{display:block;width:100%;height:auto;border-radius:1.4rem;border:3px solid rgba(255,255,255,.14);box-shadow:0 18px 40px -20px rgba(0,0,0,.8);background:#0f302c;transition:transform .45s var(--spring)}
.shot:hover img{transform:translateY(-6px) rotate(-1deg)}
.shot figcaption{font-weight:800;font-size:.92rem;color:var(--muted)}
@media (min-width:64rem){.gallery{grid-template-columns:repeat(3,minmax(0,1fr))}}

/* ---------- Accessibility ---------- */
.hands{display:grid;gap:1.25rem;align-items:center;margin-bottom:2rem}
.phone{position:relative;width:min(100%,19rem);aspect-ratio:9/16;margin-inline:auto;border-radius:2.4rem;padding:.7rem;background:linear-gradient(160deg,#20524a,#0c2b27);border:2px solid rgba(255,255,255,.18);box-shadow:0 30px 60px -30px rgba(0,0,0,.8),inset 0 0 0 6px rgba(0,0,0,.25)}
.phone__screen{position:relative;height:100%;border-radius:1.8rem;overflow:hidden;background:linear-gradient(180deg,#0b2a3a,#1d5c4b 70%,#134236)}
.phone__screen::before{content:"";position:absolute;left:50%;top:.6rem;width:30%;height:1.1rem;border-radius:999px;background:#000;transform:translateX(-50%)}
.phone__creature{position:absolute;left:50%;top:22%;width:46%;transform:translateX(-50%)}
.phone__creature .cr{width:100%;height:auto;display:block}
.phone__pad{position:absolute;bottom:7%;left:8%;width:46%;display:grid;grid-template-columns:repeat(2,1fr);gap:.4rem;animation:handswap 8s var(--ease) infinite}
.phone__pad i{display:block;aspect-ratio:1;border-radius:1rem;background:rgba(255,255,255,.16);border:1px solid rgba(255,255,255,.25)}
.phone__pad i:nth-child(1){background:var(--fern)}
.phone__pad i:nth-child(4){background:var(--sun)}
.phone__thumb{position:absolute;bottom:-6%;left:2%;width:34%;aspect-ratio:1;border-radius:50% 50% 45% 45%;background:radial-gradient(circle at 40% 30%,#f6c6a6,#d99a76);opacity:.9;animation:thumb 8s var(--ease) infinite}
.phone__label{position:absolute;top:2.2rem;left:0;right:0;text-align:center;font-weight:800;font-size:.85rem;color:var(--sun)}
.phone__label span{position:absolute;inset:0;animation:labelswap 8s var(--ease) infinite}
.phone__label span+span{animation-delay:-4s}
.hands figcaption{text-align:center;color:var(--muted)}
.access .card{padding:1.25rem}
.more{display:inline-flex;align-items:center;gap:.5rem;margin-top:1.5rem;min-height:48px;font-weight:800;color:var(--fern);text-decoration:none}
.more .icon{transition:transform .3s var(--spring)}
.more:hover .icon{transform:translateX(6px)}

/* ---------- Systems ---------- */
.systems{display:grid;grid-template-columns:repeat(2,1fr);gap:.75rem}
.system{display:flex;flex-direction:column;gap:.5rem;padding:1rem;border-radius:var(--radius-sm);background:var(--surface);border:1px solid var(--line);transition:transform .4s var(--spring),background .3s}
.system:hover{transform:scale(1.04) rotate(-1deg);background:var(--surface-2)}
.system .icon{width:1.75rem;height:1.75rem;color:var(--sun)}
.system:nth-child(3n+2) .icon{color:var(--fern)}
.system:nth-child(3n) .icon{color:var(--sky)}
.system strong{font-size:1.02rem}
.system span{font-size:.86rem;color:var(--muted);line-height:1.4}

/* ---------- Technology ---------- */
.stack{display:grid;gap:0;max-width:44rem;margin-inline:auto}
.layer{position:relative;display:grid;grid-template-columns:auto 1fr;gap:1rem;align-items:start;padding:1.25rem;border-radius:var(--radius);background:var(--surface);border:1px solid var(--line)}
.layer__badge{display:grid;place-items:center;width:3.5rem;height:3.5rem;border-radius:1.1rem;font-weight:900;font-size:1.25rem;color:#06231a;background:var(--c,var(--fern))}
.layer h3{font-size:1.25rem}
.layer small{display:block;font-weight:800;color:var(--c,var(--fern));text-transform:uppercase;letter-spacing:.06em;font-size:.75rem;margin-bottom:.25rem}
.layer p{color:var(--muted);margin-top:.35rem;font-size:.97rem}
.layer--rust{background:linear-gradient(135deg,rgba(255,138,114,.18),rgba(255,207,110,.08));border-color:rgba(255,138,114,.4)}
.flow{position:relative;height:2.75rem;width:4px;margin-inline:auto;border-radius:4px;background:repeating-linear-gradient(180deg,var(--fern) 0 8px,transparent 8px 16px);background-size:100% 32px;animation:flow 1s linear infinite;opacity:.8}
.flow::before,.flow::after{content:"";position:absolute;left:50%;width:.7rem;height:.7rem;border-radius:50%;background:var(--sun);box-shadow:0 0 12px var(--sun);transform:translateX(-50%);animation:packet 1.8s var(--ease) infinite}
.flow::after{background:var(--sky);box-shadow:0 0 12px var(--sky);animation-direction:reverse;animation-delay:-.9s}
.split{display:grid;grid-template-columns:1fr 1fr;gap:1rem}
.split .flow{margin:0 auto}
.rules{display:flex;flex-wrap:wrap;justify-content:center;gap:.6rem;margin:2rem 0 1.25rem}
.rule{display:inline-flex;align-items:center;gap:.5rem;padding:.55rem 1rem;border-radius:999px;font-weight:700;font-size:.92rem;background:rgba(255,138,114,.12);border:1px solid rgba(255,138,114,.35)}
.rule b{font-weight:900}
.rule--yes{background:rgba(111,224,154,.12);border-color:rgba(111,224,154,.4)}
.note{display:grid;grid-template-columns:auto 1fr;gap:1rem;max-width:44rem;margin:0 auto;padding:1.25rem;border-radius:var(--radius);background:rgba(255,207,110,.1);border:1px solid rgba(255,207,110,.35)}
.note .icon{width:2rem;height:2rem;color:var(--sun);animation:pulse-scale 2.4s ease-in-out infinite}
.note h3{font-size:1.1rem;margin-bottom:.3rem}
.note p{color:var(--muted);font-size:.97rem}

/* ---------- Roadmap ---------- */
.road{position:relative;display:grid;gap:1.25rem;padding-left:2.25rem;max-width:44rem;margin-inline:auto}
.road::before{content:"";position:absolute;left:.7rem;top:.5rem;bottom:.5rem;width:4px;border-radius:4px;background:linear-gradient(180deg,var(--fern),var(--sun),var(--coral),var(--lilac));transform-origin:top;transform:scaleY(var(--grow,1));transition:transform 1.6s var(--ease)}
.js .road:not(.in)::before{--grow:0}
.step{position:relative;padding:1.1rem 1.25rem;border-radius:var(--radius-sm);background:var(--surface);border:1px solid var(--line)}
.step::before{content:"";position:absolute;left:-2.05rem;top:1.35rem;width:1.1rem;height:1.1rem;border-radius:50%;background:var(--bg);border:4px solid var(--dim)}
.step--now::before{border-color:var(--fern);background:var(--fern);animation:ping 1.8s infinite}
.step--next::before{border-color:var(--sun)}
.step__status{display:inline-block;padding:.15rem .65rem;border-radius:999px;font-size:.75rem;font-weight:800;text-transform:uppercase;letter-spacing:.06em;background:var(--surface-2);color:var(--muted)}
.step--now .step__status{background:var(--fern);color:#06231a}
.step--next .step__status{background:rgba(255,207,110,.2);color:var(--sun)}
.step h3{font-size:1.15rem;margin:.45rem 0 .25rem}
.step p{color:var(--muted);font-size:.97rem}

/* ---------- FAQ ---------- */
.faq{display:grid;gap:.75rem;max-width:48rem;margin-inline:auto}
.faq details{border-radius:var(--radius-sm);background:var(--surface);border:1px solid var(--line);transition:background .3s,border-color .3s}
.faq details[open]{background:var(--surface-2);border-color:rgba(111,224,154,.4)}
.faq summary{display:flex;align-items:center;justify-content:space-between;gap:1rem;min-height:3.5rem;padding:.9rem 1.15rem;cursor:pointer;font-weight:800;font-size:1.05rem;list-style:none}
.faq summary::-webkit-details-marker{display:none}
.faq summary .icon{transition:transform .4s var(--spring);color:var(--fern)}
.faq details[open] summary .icon{transform:rotate(180deg)}
.faq details p{padding:0 1.15rem 1.15rem;color:var(--muted)}
.faq details[open] p{animation:rise .5s var(--ease)}

/* ---------- Install & CTA ---------- */
.install{display:grid;gap:1.25rem;align-items:center;padding:1.5rem;border-radius:var(--radius);background:linear-gradient(135deg,rgba(124,199,255,.16),rgba(196,178,255,.12));border:1px solid rgba(124,199,255,.35)}
.install__icon{display:grid;place-items:center;width:4.5rem;height:4.5rem;border-radius:1.4rem;background:linear-gradient(135deg,#1c574c,#0b2723);box-shadow:0 12px 30px -10px rgba(0,0,0,.6);animation:float 4s ease-in-out infinite}
.install__icon .logo{width:3rem;height:3rem;color:var(--fern)}
.install h2{font-size:1.5rem}
.install p{color:var(--muted)}
.install ul{display:grid;gap:.5rem;margin-top:.75rem}
.install li{display:flex;gap:.6rem;align-items:flex-start;font-weight:600}
.install li .icon{color:var(--sky);margin-top:.15rem}
.cta{position:relative;isolation:isolate;overflow:hidden;padding:3rem 1.5rem;border-radius:calc(var(--radius) + .75rem);text-align:center;background:linear-gradient(135deg,#1f6b52,#0f3d4a)}
.cta::before{content:"";position:absolute;left:50%;top:50%;width:200vmax;height:200vmax;z-index:-1;background:conic-gradient(from 0deg,rgba(111,224,154,.25),rgba(255,207,110,.2),rgba(255,138,114,.2),rgba(124,199,255,.2),rgba(111,224,154,.25));transform:translate(-50%,-50%);animation:spin-center 20s linear infinite}
.cta h2{font-size:clamp(1.9rem,8vw,3.2rem)}
.cta p{max-width:34rem;margin:.75rem auto 1.5rem;color:#e0efe8}
.cta__crew{display:flex;justify-content:center;gap:.25rem;margin-bottom:1rem}
.cta__crew .cr{width:3.6rem;height:3.6rem;animation:hop 2.4s var(--ease) infinite;animation-delay:calc(var(--i) * 160ms)}
.cta__badges{display:flex;flex-wrap:wrap;justify-content:center;gap:.6rem;margin-top:1.25rem}
.store{display:inline-flex;align-items:center;gap:.6rem;padding:.6rem 1rem;border-radius:1rem;background:rgba(0,0,0,.35);border:1px solid var(--line);font-size:.85rem;text-align:left;line-height:1.25}
.store strong{display:block;font-size:1rem}

/* ---------- Footer ---------- */
.wave{display:block;width:100%;height:3rem}
.wave__a{fill:#0b2723;animation:wave 9s ease-in-out infinite alternate}
.wave__b{fill:#081e1c;animation:wave 7s ease-in-out infinite alternate-reverse}
.footer{position:relative;overflow:clip;background:#081e1c;padding:2rem 0 1.5rem;color:var(--muted)}
.footer__brand{display:grid;gap:.85rem;padding-bottom:1.75rem;border-bottom:1px solid var(--line)}
.footer__brand .brand{color:var(--text)}
.footer__brand p{max-width:34rem}
.footer__tag{font-size:1.15rem;font-weight:800;color:var(--text)}
.footer__values{display:flex;flex-wrap:wrap;gap:.5rem}
.footer__values li{display:inline-flex;align-items:center;gap:.4rem;padding:.35rem .75rem;border-radius:999px;background:var(--surface);border:1px solid var(--line);font-size:.82rem;font-weight:700;color:var(--text)}
.footer__values .icon{width:1rem;height:1rem;color:var(--fern)}
.footer__cols{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:1.75rem 1rem;padding:1.75rem 0}
.footer__pair{display:grid;gap:1.75rem;align-content:start}
.footer__cols h2{font-size:.85rem;text-transform:uppercase;letter-spacing:.08em;color:var(--fern);margin-bottom:.5rem;text-wrap:balance}
.footer__cols ul{display:grid}
.footer__cols a{display:inline-flex;align-items:center;min-height:48px;line-height:1.3;text-decoration:none;color:var(--muted);transition:color .2s,transform .3s var(--spring)}
.footer__cols a:hover{color:var(--text);transform:translateX(4px)}
.footer__cols a[aria-current]{color:var(--text);font-weight:800}
.footer__apps{display:grid;gap:.75rem;padding:1.25rem 0;border-top:1px solid var(--line)}
.footer__platforms{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.6rem}
.footer__platforms .store:last-child{grid-column:1/-1}
.footer__platforms .icon{color:var(--fern)}
.footer__install{border-radius:1rem;border:1px solid rgba(111,224,154,.4);background:linear-gradient(135deg,rgba(111,224,154,.16),rgba(124,199,255,.1));color:var(--text)}
.footer__install summary{display:flex;align-items:center;gap:.6rem;min-height:3.5rem;padding:.6rem 1rem;border-radius:1rem;font-weight:800;cursor:pointer;list-style:none}
.footer__install summary::-webkit-details-marker{display:none}
.footer__install .icon{color:var(--fern)}
.footer__install li>:first-child,.footer__install summary>:first-child,.footer__platforms .store>:first-child{flex:none}
.footer__chevron{margin-left:auto;transition:transform .3s var(--ease)}
.footer__chevron .icon{width:1.25rem;height:1.25rem}
.footer__install[open] .footer__chevron{transform:rotate(180deg)}
.footer__install ul{display:grid;gap:.9rem;padding:.35rem 1rem 1.1rem}
.footer__install li{display:flex;gap:.6rem;font-size:.92rem;line-height:1.45;color:var(--muted)}
.footer__install strong{display:block;color:var(--text)}
.footer__meta{display:flex;flex-wrap:wrap;gap:.4rem 1.25rem;padding:1.1rem 0;border-top:1px solid var(--line);font-size:.88rem}
.footer__meta li{display:inline-flex;align-items:center;gap:.4rem}
.footer__meta .icon{width:1rem;height:1rem;color:var(--fern)}
.footer__end{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:.85rem 1rem;align-items:center;padding-top:1.5rem;border-top:1px solid var(--line);font-size:.9rem;line-height:1.5}
.footer__copy{color:var(--text);text-wrap:balance}
.footer__notice,.footer__sign{grid-column:1/-1;max-width:44rem}
.footer__dash{grid-column:1/-1;width:3.5rem;height:4px;border-radius:4px;background:linear-gradient(90deg,var(--fern),var(--sun),var(--coral))}
.footer__sign{font-size:1rem;color:var(--text);text-wrap:balance}
.totop{grid-column:2;grid-row:1;display:grid;place-items:center;width:52px;height:52px;border-radius:50%;background:var(--surface);border:1px solid var(--line);color:var(--text);transition:transform .35s var(--spring),background .2s}
.totop:hover{transform:translateY(-4px);background:var(--surface-2)}
.totop .icon{animation:nudge-up 1.8s ease-in-out infinite}
.footer__crew{position:absolute;right:.5rem;top:.75rem;width:5rem;opacity:.9;pointer-events:none;animation:float 6s var(--ease) infinite}
.footer__crew .cr{width:100%;height:auto}
@media (max-width:21.9rem){.footer__platforms{grid-template-columns:1fr}}
@media (display-mode:standalone){.footer__install{display:none}}
.footer .fireflies .firefly{width:4px;height:4px}

/* ---------- Playable prototype ---------- */
.nav__play{display:inline-flex;align-items:center;gap:.35rem;background:var(--fern);color:#06231a!important;font-weight:800!important}
.nav__play:hover{background:#8af0ad!important}
.nav__play .icon{width:1rem;height:1rem}
.bar .bar__play{color:var(--text)}
.bar .bar__play .icon{color:#06231a;background:var(--fern);border-radius:999px;padding:.3rem;width:min(2.1rem,33.6px);height:min(2.1rem,33.6px);box-shadow:0 0 0 0 rgba(111,224,154,.6);animation:ping 2.4s infinite}
.page-hero--play{padding-bottom:1.25rem}
.page-hero--play .pill{margin-bottom:1rem}
.game{display:grid;grid-template-columns:minmax(0,1fr);gap:.85rem;max-width:42rem;margin:0 auto}
.gquest{display:flex;gap:.75rem;align-items:flex-start;padding:.9rem 1rem;border-radius:var(--radius-sm);background:rgba(255,207,110,.1);border:1px solid rgba(255,207,110,.35);line-height:1.4}
.gquest--story{border-color:rgba(255,212,92,.45);background:linear-gradient(135deg,rgba(255,212,92,.12),transparent)}
.gquest strong{color:var(--sun)}
.gquest__icon{font-size:1.5rem;line-height:1}
.gquest:empty{display:none}
.gpause{display:none}
.gpause.is-open{display:grid;position:sticky;top:calc(env(safe-area-inset-top) + 4.6rem);z-index:20;box-shadow:0 8px 24px rgba(0,0,0,.35);background:#163a40;gap:.8rem;padding:1rem;border-radius:var(--radius-sm);border:2px solid rgba(120,200,255,.55);line-height:1.5}
.gpause__text{margin:0;font-size:1.05rem}
.gpause .gtoggle{justify-self:start;min-height:48px;color:var(--text);font-size:1rem}
.game[data-hand="right"] .gpause .gtoggle{justify-self:end}
.gquest__list{margin:.3rem 0 0;padding:0;list-style:none;display:grid;gap:.3rem;overflow-wrap:anywhere}
.grival{font-weight:700;letter-spacing:.04em;color:var(--sun)}
.cast{list-style:none;margin:2rem 0 0;padding:0;display:grid;gap:1rem;grid-template-columns:repeat(auto-fill,minmax(min(100%,16rem),1fr))}
.cast__one{display:flex;gap:1rem;align-items:center;padding:1rem;border-radius:var(--radius-sm);background:rgba(255,255,255,.04);border:1px solid rgba(255,255,255,.08)}
.cast__one h3{margin:0 0 .25rem;font-size:1.1rem}
.cast__one p{margin:0;line-height:1.45;opacity:.9}
.cast__face{flex:0 0 4.5rem;aspect-ratio:3/4;border-radius:.6rem;background-color:var(--bg);background-image:url(../people/everyone.jpg?v=5);background-size:1000% 2500%}
.gquest__chapter{opacity:.8;font-weight:600;white-space:nowrap}
.grecap{border-radius:var(--radius-sm);border:1px solid rgba(255,212,92,.3);padding:.2rem .9rem;overflow-wrap:anywhere}
.grecap:has(.grecap__list:empty){display:none}
.grecap summary{min-height:44px;display:flex;align-items:center;cursor:pointer;font-weight:600;color:var(--sun)}
.grecap__list{margin:.3rem 0 .8rem;padding-left:1.3rem;display:grid;gap:.6rem;line-height:1.45;max-height:60vh;overflow-y:auto}
.gstage{border-radius:var(--radius);overflow:hidden;border:1px solid var(--line)}
.gscene{position:relative;min-height:17rem;padding:1rem;background:linear-gradient(180deg,#0f3a46,#1d5c4b 65%,#134236);display:grid;gap:.75rem;align-content:space-between}
.gname{display:flex;flex-wrap:wrap;gap:.35rem;align-items:baseline;line-height:1.2}
.gname span{color:var(--muted);font-size:.85rem;font-weight:700}
.gsmall{font-size:.8rem;color:var(--muted);font-weight:700}
.gbar{height:.6rem;border-radius:999px;background:rgba(0,0,0,.35);overflow:hidden;margin:.3rem 0}
.gbar span{display:block;height:100%;border-radius:inherit;transition:width .6s var(--spring)}
.gbar--hp span{background:linear-gradient(90deg,#6fe09a,#b8f5a8)}
.gbar--trust span{background:linear-gradient(90deg,#ff8a9c,#ffcf6e)}
.gbar--bond span{background:linear-gradient(90deg,#ff8a9c,#c4b2ff)}
.gbar--xp{height:.4rem}
.gbar--xp span{background:linear-gradient(90deg,#5cb8ff,#9fe3ff)}
.gsex{display:inline-block;font-weight:800;font-size:1.05em;line-height:1;margin:0 .15rem;vertical-align:-.05em}
.gsex--Male{color:#7cc7ff}
.gsex--Female{color:#ff9ac0}
.gsex--Both{color:#c9b2ff}
.gfoe{justify-self:end;text-align:right;width:min(100%,15rem);display:grid;justify-items:end}
.gfoe .gbar{width:100%}
.gfoe__art{width:7.5rem;height:7.5rem;display:block;margin-top:.25rem}
.gfoe__art.is-resting{filter:saturate(.7);transform:rotate(-8deg) scale(.95)}
.gally{display:flex;align-items:flex-end;gap:.75rem;width:min(100%,17rem)}
.gally>div{flex:1;min-width:0}
.gally__art{width:6rem;height:6rem;flex:none;transform:scaleX(-1)}
.gplace{text-align:center}
.gplace__name{font-size:1.5rem;font-weight:900;overflow-wrap:anywhere}
.gplace__weather{display:inline-block;margin-top:.3rem;padding:.15rem .7rem;border-radius:999px;background:rgba(8,16,24,.78);font-size:.85rem;font-weight:800;color:#fff}
.gplace__story{color:var(--muted);max-width:28rem;margin:.25rem auto 0}
.gscene:has(.gplace--Camp){background:linear-gradient(180deg,#2a2440,#5a3b3a 60%,#2f2a22)}
.gscene:has(.gplace--River){background:linear-gradient(180deg,#0d3550,#1d5b7a 60%,#174a5a)}
.gscene:has(.gplace--Grove){background:linear-gradient(180deg,#123b2c,#2f7a4f 60%,#1b4d33)}
.gscene:has(.gplace--Cave){background:linear-gradient(180deg,#141821,#2b2f3d 60%,#1b1e27)}
.gscene:has(.gplace--Cliffs){background:linear-gradient(180deg,#5b7fa8,#8aa3b8 55%,#4d5a63)}
.gscene:has(.gplace--Lake){background:radial-gradient(60% 40% at 50% 30%,rgba(255,230,120,.25),transparent 70%),linear-gradient(180deg,#0b1533,#1f3a6b 60%,#123a4a)}
.gscene:has(.gplace--Summit){background:linear-gradient(180deg,#f3a86b,#c96f7a 45%,#5a4a7a)}
.gplace__zone{display:inline-block;margin-bottom:.35rem;padding:.15rem .7rem;border-radius:999px;background:rgba(0,0,0,.25);font-size:min(.75rem,4cqi);font-weight:800;text-transform:uppercase;letter-spacing:.08em;color:var(--sun)}
.gteam{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.6rem}
.gmate{padding:.6rem;border-radius:1rem;background:rgba(0,0,0,.22);border:1px solid var(--line);text-align:center}
.gmate .gname{justify-content:center}
.gmate.is-ready{border-color:var(--sun);box-shadow:0 0 0 3px rgba(255,207,110,.25)}
.gmate__art{width:4.5rem;height:4.5rem;display:block;margin:0 auto}
.glog{display:grid;gap:.35rem;padding:.85rem 1rem;border-radius:var(--radius-sm);background:var(--surface);border:1px solid var(--line);min-height:6rem;font-size:.95rem}
.glog li{color:var(--muted);line-height:1.4}
.glisten{display:flex;justify-content:flex-end;flex-wrap:wrap;gap:.5rem}
.gsettings__title:focus{outline:none}.gsettings .glisten{margin:0 0 .75rem}
.game[data-hand="left"] .glisten{justify-content:flex-start}
.glisten .gtoggle{display:inline-flex;align-items:center;gap:.4rem;color:var(--text)}
.glisten .icon{width:1.2rem;height:1.2rem}
.glog li.is-new{color:var(--text);font-weight:700;animation:rise .45s var(--ease)}
.gpad{display:grid;grid-template-columns:repeat(auto-fit,minmax(max(min(100%,calc(6.5rem * var(--gscale,1.25))),calc(50% - .3rem)),1fr));gap:.6rem}
.game[data-hand="right"] .gpad{direction:rtl}
.gpad>*{direction:ltr}
.gbtn{display:flex;align-items:center;gap:.5rem;min-height:3.5rem;padding:.6rem .85rem;border-radius:1.1rem;border:1px solid var(--line);background:var(--surface-2);font-weight:800;font-size:.95rem;text-align:left;line-height:1.2;cursor:pointer;transition:transform .25s var(--spring),background .2s;-webkit-tap-highlight-color:transparent}
.gbtn span:last-child{min-width:0;overflow-wrap:anywhere}
.gbtn .icon{width:1.3rem;height:1.3rem;color:var(--fern)}
.gbtn>span:first-child{flex:none;display:flex}
.gbadges{display:flex;flex-wrap:wrap;gap:.4rem;margin:0;padding:0;list-style:none}
.gbadges .gchip{overflow-wrap:anywhere}
.gadventure{margin:0;padding:0;list-style:none;display:grid;gap:.3rem}
.gadventure li{overflow-wrap:anywhere;line-height:1.4}
.gbtn__emoji{display:flex;align-items:center;justify-content:center;width:1.3rem;font-size:1.15em;line-height:1}
.gbtn__hint{display:block;margin-top:.1rem;font-size:.8em;font-weight:700;opacity:.8}
.gbtn__side{display:flex;gap:.3em;align-items:center}.gbtn__side.is-none{display:none}
.gbtn:active{transform:scale(.95)}
.gbtn:hover{background:rgba(255,255,255,.16)}
.gbtn--main{min-height:4.25rem;font-size:1.05rem;background:linear-gradient(135deg,#8af0ad,var(--fern) 50%,#3cbf77);color:#06231a;border-color:transparent}
.gbtn--main .icon{color:#06231a}
.gbtn--main:hover{background:linear-gradient(135deg,#9af5ba,#7fe8a6 50%,#46c982)}
.gchip{padding:.25rem .65rem;border-radius:999px;background:var(--surface);border:1px solid var(--line);color:var(--text);font-weight:700}
.gsettings{display:flex;flex-wrap:wrap;gap:.6rem;padding-top:.5rem;border-top:1px solid var(--line)}
.gseg{display:flex;padding:.25rem;border-radius:999px;background:var(--surface);border:1px solid var(--line)}
.gseg button,.gtoggle{min-height:2.9rem;padding:.4rem .9rem;border-radius:999px;border:0;background:none;font-weight:800;font-size:.9rem;cursor:pointer;color:var(--muted)}
.gseg button[aria-pressed="true"]{background:var(--fern);color:#06231a}
.gtoggle{border:1px solid var(--line);background:var(--surface)}
.gtoggle[aria-pressed="true"]{background:var(--sun);color:#2a1a05;border-color:var(--sun)}
.gtoggle--reset{margin-left:auto}
@media (min-width:40rem){
  .gpad{width:26rem;max-width:100%}
  .game[data-hand="right"] .gpad{justify-self:end}
  .game[data-hand="left"] .gpad{justify-self:start}
  .gteam{grid-template-columns:repeat(4,minmax(0,1fr))}
  .gfoe__art{width:9rem;height:9rem}
}
/* Creatures: the team in order, the refuge, the bestiary */
.groster{display:grid;grid-template-columns:minmax(0,1fr);gap:.6rem;padding-top:.75rem;border-top:1px solid var(--line)}
.groster__title{font-size:1.35rem}
.groster__sub{font-size:1.05rem;margin-top:.6rem;color:var(--sun)}
.groster__team,.groster__refuge{display:grid;gap:.5rem}
.gcard{position:relative;display:grid;grid-template-columns:auto 1fr;gap:.35rem .75rem;align-items:center;padding:.6rem .7rem;border-radius:1rem;background:var(--surface);border:1px solid var(--line);animation:rise .4s var(--ease)}
.gcard.is-lead{border-color:rgba(111,224,154,.55);background:rgba(111,224,154,.1)}
.gcard__pos{position:absolute;top:.35rem;left:.35rem;display:grid;place-items:center;width:1.5rem;height:1.5rem;border-radius:50%;background:var(--fern);color:#06231a;font-size:.8rem;font-weight:900}
.gcard__art .cr{width:3.6rem;height:3.6rem;display:block}
.gcard__info{min-width:0}
.gcard__actions{grid-column:1/-1;display:flex;flex-wrap:wrap;gap:.4rem}
.game[data-hand="right"] .gcard__actions{justify-content:flex-end}
.gmini{display:inline-flex;align-items:center;gap:.35rem;min-height:2.9rem;padding:.35rem .8rem;border-radius:999px;border:1px solid var(--line);background:var(--surface-2);font-weight:800;font-size:.85rem;cursor:pointer;transition:transform .2s var(--spring)}
.gmini:active{transform:scale(.94)}
.gmini .icon{width:1.1rem;height:1.1rem;color:var(--fern)}
.gempty{color:var(--muted);font-size:.9rem;list-style:none}.gbest .gempty{grid-column:1/-1}
.gbest{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,7.5rem),1fr));gap:.5rem}
.gmore{margin:.75rem 0 0}.gmore:empty{display:none}.gmore__btn{width:100%;justify-content:center}
.gshelves{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.5rem;margin:0 0 .75rem}
@media (min-width:30rem){.gshelves{grid-template-columns:repeat(4,minmax(0,1fr))}}
.gshelf{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:0 .4rem;min-height:2.75rem;width:100%;text-align:left}
.gshelf.is-on{background:var(--fern);color:#06231a;border-color:transparent}
.game.is-contrast .gshelf.is-on{background:#ffe14d;color:#000}
.gshelf__n{margin-left:auto;font-variant-numeric:tabular-nums;opacity:.85}
.gbeast{display:grid;justify-items:center;text-align:center;gap:.2rem;padding:.7rem .5rem;border-radius:1rem;background:var(--surface);border:1px solid var(--line)}
.gbeast__art .cr{width:4.2rem;height:4.2rem;display:block}
.gbeast{content-visibility:auto;contain-intrinsic-size:auto 13rem}
.gbeast__art *{animation:none!important}
html:has(.gworld.is-live) :is(.firefly,.pill__dot,.grad,.wave__a,.wave__b,.footer__crew *,.gcard__art *,.title span){animation:none!important}
html:has(.gworld.is-live) .firefly{display:none}
.gbeast.is-unknown .gbeast__art{filter:brightness(0) opacity(.35)}
.gbeast.is-friend{border-color:rgba(255,138,156,.45)}
.gbeast__badges{display:flex;flex-wrap:wrap;justify-content:center;gap:.25rem}
.gbeast__badges .gchip{font-size:.72rem;padding:.1rem .5rem}
.gchip--friend{background:rgba(255,138,156,.2)!important;border-color:rgba(255,138,156,.5)!important}
.gbeast__story{font-size:.8rem;color:var(--muted);line-height:1.35}
.gbeast__story:empty,.gbeast__badges:empty{display:none}
.gbeast__go{margin:.2rem 0 0;display:grid;gap:.35rem}
.gbeast__go .gmini{width:100%;justify-content:center}
.gbeast__where{margin:0;font-size:.76rem;line-height:1.35;text-align:left;overflow-wrap:anywhere}
@media (min-width:40rem){.gbest{grid-template-columns:repeat(3,minmax(0,1fr))}.groster__team,.groster__refuge{grid-template-columns:repeat(2,minmax(0,1fr))}}
/* Accessibility settings, applied to the prototype */
.gsettings{display:grid;grid-template-columns:minmax(0,1fr);gap:.75rem;padding-top:.75rem;border-top:1px solid var(--line)}
.gsettings__list{display:grid;grid-template-columns:minmax(0,1fr);gap:.6rem}
.gsettings__group{margin:.9rem 0 0;font-size:calc(1.05rem * var(--gtext,1));color:var(--sun)}
.gsettings__group:first-of-type{margin-top:.3rem}
.gsetting{display:grid;gap:.4rem;padding:.7rem .8rem;border-radius:1rem;background:var(--surface);border:1px solid var(--line)}
.gsetting__name{display:grid;gap:.1rem}
.gsetting__name span{font-size:.85rem;color:var(--muted)}
.gsetting__listen{justify-self:end}.game[data-hand="left"] .gsetting__listen{justify-self:start}
.gsetting .gseg{flex-wrap:wrap;border-radius:1.2rem;width:fit-content;max-width:100%}
.gpeople{grid-template-columns:minmax(0,1fr)}.gpeople__now .gsetting__name{min-width:0;overflow-wrap:anywhere}
.gpeople__now{display:flex;gap:.9rem;align-items:center;cursor:pointer;list-style:none}
.gpeople__now::-webkit-details-marker{display:none}
.gpeople__face{display:block;aspect-ratio:3/4;border-radius:.6rem;background-color:var(--bg);background-image:url(../people/everyone.jpg?v=5);background-size:1000% 2500%}
.gpeople__now .gpeople__face{width:4.5rem;flex:none;border:2px solid var(--fern);border-radius:.9rem}
.gpeople__who{display:flex;gap:.4rem;margin-top:.9rem;flex-wrap:wrap}
.gpeople__who label{position:relative;display:inline-flex;align-items:center;min-height:2.9rem;padding:.4rem 1rem;border-radius:999px;border:2px solid var(--line);background:var(--surface);color:var(--muted);font-weight:800;font-size:.9rem;cursor:pointer}
.gpeople__who input{position:absolute;opacity:0;width:1px;height:1px}
.gpeople__who label:has(input:checked){background:var(--fern);border-color:var(--fern);color:#06231a}
.gpeople__who label:has(input:focus-visible){outline:3px solid var(--fern);outline-offset:2px}
.gpeople:has(#gpeople-f:checked) .gpeople__grid button[data-who="m"],.gpeople:has(#gpeople-m:checked) .gpeople__grid button[data-who="f"]{display:none}
.gpeople__grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(4.6rem,1fr));gap:.5rem;margin-top:.9rem;max-height:28rem;overflow-y:auto;overscroll-behavior:contain;padding:.2rem}
.gpeople__grid button{display:grid;gap:.15rem;padding:.25rem;border-radius:.9rem;border:2px solid var(--line);background:var(--surface);color:var(--muted);font-weight:800;font-size:.75rem;cursor:pointer;min-height:2.9rem}
.gpeople__grid button[aria-pressed="true"]{border-color:var(--fern);color:var(--text)}
.game[data-hand="right"] .gsetting .gseg{justify-self:end}
.gfile .gtoggle{display:flex;align-items:center;gap:.45rem;justify-self:stretch;max-width:100%;border-radius:1.2rem;text-align:start;color:var(--text);font-size:calc(.9rem * var(--gtext,1))}
.gfile .gtoggle>span:first-child:not(:only-child){flex:none;display:inline-flex}.gfile .gtoggle svg{width:1.25em;height:1.25em}
.gfile__answer{display:grid;gap:.5rem}.gfile__answer:empty{display:none}
.gfile__said{margin:0;display:grid;gap:.15rem;padding:.5rem .7rem;border-radius:.8rem;border-inline-start:4px solid var(--fern);background:var(--bg)}
.gfile__said--bad{border-inline-start-color:var(--coral)}.gfile__said:focus{outline:none}
.gfile__take{border-color:var(--sun)}
.gnew{display:grid;gap:.5rem}.gnew .gtoggle{display:flex;align-items:center;justify-self:stretch;max-width:100%;border-radius:1.2rem;text-align:start;color:var(--text);font-size:calc(.9rem * var(--gtext,1))}
.gnew .gtoggle--reset{justify-self:end;margin:0}.game[data-hand="left"] .gnew .gtoggle--reset{justify-self:start}.gnew__tip{font-size:.85em;color:var(--muted)}.gnew__erase{border-color:var(--coral)}
.game{--gscale:1.25}
.game .gbtn{min-height:calc(2.8rem * var(--gscale));font-size:calc(.76rem * var(--gscale))}
.game .gbtn--main{min-height:calc(3.4rem * var(--gscale));font-size:calc(.84rem * var(--gscale))}
.game .gmini,.game .gseg button{min-height:calc(2.3rem * var(--gscale));font-size:calc(.7rem * var(--gscale))}
.game{--gtext:calc(var(--gscale) / 1.25)}
.game .glog{font-size:calc(.95rem * var(--gtext))}
.game .gquest,.game .gbagpanel,.game .gsetting{font-size:calc(1rem * var(--gtext))}
.game .gpause__text{font-size:calc(1.05rem * var(--gtext))}
.game .gsmall{font-size:calc(.8rem * var(--gtext))}
.game .gname span,.game .gsetting__name span{font-size:calc(.85rem * var(--gtext))}
.game[data-speed="slow"] .glog li.is-new{animation:type 2.4s steps(40) both}
.game[data-speed="normal"] .glog li.is-new{animation:type 1.2s steps(40) both}
.game[data-speed="fast"] .glog li.is-new{animation:type .5s steps(40) both}
.game[data-speed="instant"] .glog li.is-new{animation:none}
@keyframes type{from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0 0 0 0)}}
.game.is-calm *,.game.is-calm *::before,.game.is-calm *::after{animation:none!important;transition:none!important}
.game.is-contrast{--line:rgba(255,255,255,.7);--muted:#ffffff}
.game.is-contrast .gscene,.game.is-contrast .glog,.game.is-contrast .gcard,.game.is-contrast .gsetting,.game.is-contrast .gbeast,.game.is-contrast .gquest{background:#000!important;border:2px solid #fff}
.game.is-contrast .gbtn{background:#000;color:#fff;border:2px solid #fff}
.game.is-contrast .gbtn--main{background:#ffe14d;color:#000;border-color:#ffe14d}
.game.is-contrast .gbtn .icon{color:currentColor}
.game[data-edge=left]::after,.game[data-edge=right]::after{content:"";position:fixed;top:0;bottom:0;width:.5rem;background:linear-gradient(180deg,#ff5a3c,#ffb020);z-index:60;pointer-events:none}
.game[data-edge=left]::after{left:0}
.game[data-edge=right]::after{right:0}
.game.is-contrast[data-edge]::after{background:#ffe14d}
.game[data-edge=left] .gbtn:has(.gbtn__side[data-side=left]),.game[data-edge=right] .gbtn:has(.gbtn__side[data-side=right]){box-shadow:inset 0 0 0 2px #ffb020}
.game[data-edge=left] .gbtn:has(.gbtn__side[data-side=left]){border-left:.4rem solid #ff7a2e}
.game[data-edge=right] .gbtn:has(.gbtn__side[data-side=right]){border-right:.4rem solid #ff7a2e}
.game.is-contrast[data-edge=left] .gbtn:has(.gbtn__side[data-side=left]),.game.is-contrast[data-edge=right] .gbtn:has(.gbtn__side[data-side=right]){border-color:#ffe14d;box-shadow:inset 0 0 0 2px #ffe14d}
/* Scanning: the lit button, and the big button that chooses it */
.game .gbtn.is-lit,.game .glisten .gtoggle.is-lit{outline:4px solid var(--sun);outline-offset:3px;transform:scale(1.04);box-shadow:0 0 0 8px rgba(255,207,110,.3)}
.gscan{position:sticky;bottom:calc(var(--bar) + .5rem + env(safe-area-inset-bottom));z-index:5}
.gchoose{display:flex;align-items:center;justify-content:center;gap:.75rem;width:100%;min-height:calc(4.5rem * var(--gscale));border:0;border-radius:1.4rem;background:linear-gradient(135deg,#ffe29b,var(--sun) 50%,#ffab4a);color:#2a1a05;font-weight:900;font-size:calc(1rem * var(--gscale));cursor:pointer;box-shadow:0 12px 30px -10px rgba(0,0,0,.6)}
.game[data-hold=on] :is(.gpad .gbtn,.gbagitem .gmini,.gcard__actions .gmini,.gbeast__seek,.gbeast__listen,.gchoose:not(.gchoose--next)){position:relative;overflow:hidden;-webkit-touch-callout:none;-webkit-user-select:none;user-select:none}
.game[data-hold=on] :is(.gpad .gbtn,.gbagitem .gmini,.gcard__actions .gmini,.gbeast__seek,.gbeast__listen,.gchoose:not(.gchoose--next))::after{content:"";position:absolute;left:0;right:0;bottom:0;height:.35rem;background:var(--fern);transform:scaleX(0);transform-origin:left;pointer-events:none}
.game[data-hold=on] .gchoose:not(.gchoose--next)::after{background:#2a1a05}
.game.is-contrast[data-hold=on] :is(.gpad .gbtn,.gbagitem .gmini,.gcard__actions .gmini,.gbeast__seek,.gbeast__listen,.gchoose:not(.gchoose--next))::after{background:#ff0;height:.45rem}
.game[data-hold=on] :is(.gpad .gbtn,.gbagitem .gmini,.gcard__actions .gmini,.gbeast__seek,.gbeast__listen,.gchoose:not(.gchoose--next)):active::after,.game.is-calm[data-hold=on] :is(.gpad .gbtn,.gbagitem .gmini,.gcard__actions .gmini,.gbeast__seek,.gbeast__listen,.gchoose:not(.gchoose--next)):active::after{transform:scaleX(1);transition:transform var(--ghold) linear!important}
.gchoose .icon{width:calc(1.6rem * var(--gscale));height:calc(1.6rem * var(--gscale))}
.gchoose:active{transform:scale(.97)}
.gscan{display:flex;flex-wrap:wrap;gap:.5rem;min-width:0}
.game[data-hand="left"] .gscan{flex-direction:row-reverse}
.gscan>.gchoose{flex:1 1 max-content;width:auto;max-width:100%;overflow-wrap:anywhere}
.gchoose--next{background:var(--bg-3);color:var(--text);border:2px solid var(--sun)}
@media (min-width:64rem){.gscan{bottom:1rem}}
/* The open world in 3D: the canvas, with the 2D scene as a light overlay */
.gstage{position:relative}
/* The controls over the world grow with « Taille des boutons » but always fit the stage, from
   a 320 px phone to a tablet: the joystick, the view buttons and the minimap share its width
   and height, and no button gets smaller than 2.75rem (44 px). */
.gstage:has(.gworld.is-live){container-type:inline-size;--gh:min(64vh,34rem);--gstick:min(calc(7.5rem * var(--gscale,1)),42cqi,calc(var(--gh) * .36));--gbtn:max(44px,min(calc(3.5rem * var(--gscale,1)),calc((100cqi - var(--gstick) - 2.7rem) / 2),calc((var(--gh) - 7rem) / 3)));--gmm:min(calc(5.6rem * var(--gscale,1)),28cqi,calc(var(--gh) * .3))}
.gworld{display:none}
.gworld.is-live{display:block;width:100%;height:min(64vh,34rem);touch-action:pan-y;cursor:pointer;background:#0f3a46}
.gstage:has(.gworld.is-live) .goverlay{position:absolute;inset:0;pointer-events:none}
.gstage:has(.gworld.is-live) .gscene{min-height:0;height:100%;background:none!important;padding:.75rem;align-content:space-between}
.gstage:has(.gworld.is-live) .gfoe__art,.gstage:has(.gworld.is-live) .gally__art,.gstage:has(.gworld.is-live) .gteam,.gstage:has(.gworld.is-live) .gplace__story{display:none}
.gstage:has(.gworld.is-live) .gplace{text-align:left;padding-right:calc(var(--gmm) + .4rem)}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gplace{text-align:right;padding-right:0;padding-left:calc(var(--gmm) + .4rem)}
.gstage:has(.gworld.is-live) .gplace__name{font-size:min(1.05rem,5.5cqi);text-shadow:0 2px 8px rgba(0,0,0,.6)}
.gstage:has(.gworld.is-live) .gfoe,.gstage:has(.gworld.is-live) .gally{padding:.5rem .7rem;border-radius:1rem;background:rgba(6,25,26,.72);backdrop-filter:blur(6px)}
.gstage:has(.gworld.is-live) .gally{justify-self:start;width:min(100%,13rem)}
.ghint{display:none}
.gstage:has(.gworld.is-live) .ghint{display:block;position:absolute;left:.75rem;right:.75rem;bottom:.6rem;margin:0;padding:.4rem .7rem;border-radius:.8rem;background:rgba(6,25,26,.7);font-size:min(.8rem,4.2cqi);font-weight:700;color:var(--muted);pointer-events:none;text-align:center}
.gstage:has(.gworld.is-live):has(.gfoe) .ghint{display:none}
.gstage:has(.gworld.is-live) .ghint{animation:ghint-out .8s ease 7s forwards}
/* Without animations (calm mode, less motion) the hint would never fade and would stay
   under the joystick and the view buttons: read aloud only. */
html.calm .gstage:has(.gworld.is-live) .ghint,.game.is-calm .gstage:has(.gworld.is-live) .ghint{width:1px;height:1px;overflow:hidden;clip-path:inset(50%);padding:0;white-space:nowrap}
@media (prefers-reduced-motion:reduce){.gstage:has(.gworld.is-live) .ghint{width:1px;height:1px;overflow:hidden;clip-path:inset(50%);padding:0;white-space:nowrap}}
.gstick{display:none}
.gstage:has(.gworld.is-live) .gstick{display:block;position:absolute;bottom:.8rem;right:.8rem;width:var(--gstick);height:var(--gstick);border-radius:50%;background:radial-gradient(circle,rgba(6,25,26,.35),rgba(6,25,26,.6));border:3px solid rgba(201,247,201,.55);touch-action:none;z-index:3;box-shadow:0 .4rem 1.2rem rgba(0,0,0,.3)}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gstick{right:auto;left:.8rem}
.gstage:has(.gworld.is-live):has(.gfoe) .gstick{display:none}
.gstick__knob{position:absolute;left:30%;top:30%;width:40%;height:40%;border-radius:50%;background:linear-gradient(145deg,#c9f7c9,#5fd38d);box-shadow:0 .2rem .6rem rgba(0,0,0,.35);transition:transform .08s linear;pointer-events:none}
.is-calm .gstick__knob{transition:none}
.gbagbtn{position:absolute;z-index:4;top:.6rem;left:.6rem;display:flex;align-items:center;gap:.25rem;min-height:2.75rem;padding:.3rem .7rem;border-radius:999px;border:2px solid rgba(201,247,201,.6);background:rgba(8,30,28,.78);color:var(--text);font-weight:800;font-size:1.2rem}
.gbagbtn__n{font-size:.85rem}
.gbagbtn[aria-expanded=true]{background:var(--fern);color:#0b2c1c}
.gstage:has(.gworld.is-live) .gbagbtn{left:auto;right:.6rem;top:calc(1.1rem + var(--gmm))}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gbagbtn{right:auto;left:.6rem}
/* In a battle, the bag goes down on the right, away from the creature's panel (bottom
   left), whichever hand plays. */
.game[data-hand=left] .gstage:has(.gworld.is-live):has(.gfoe) .gbagbtn{top:auto;bottom:.6rem;left:auto;right:.6rem}
.gstage:has(.gworld.is-live):has(.gfoe) .gbagbtn{top:auto;bottom:.6rem;right:.6rem}
.gbagpanel{display:none}
.gbagpanel.is-open{display:grid;grid-template-columns:minmax(0,1fr);gap:.5rem;position:absolute;z-index:8;left:.6rem;right:.6rem;top:.6rem;max-height:calc(100% - 1.2rem);overflow:auto;padding:.8rem;border-radius:1.2rem;background:rgba(8,30,28,.95);border:1px solid var(--line);overscroll-behavior:contain}
.gbagpanel__head{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:.5rem}.gbagpanel__head h2{min-width:0;overflow-wrap:anywhere}
.gbagpanel__head h2{margin:0;font-size:1.2rem}
.gcoins{margin-left:auto;padding:.2rem .6rem;border-radius:999px;background:var(--surface);border:1px solid var(--line);font-weight:700;white-space:nowrap}
.gbagpanel__list{display:grid;grid-template-columns:minmax(0,1fr);gap:.5rem}
.gbagpanel__pocket{margin:.4rem 0 0;font-size:.95rem;color:var(--sun)}
.gbagitem{display:grid;grid-template-columns:auto minmax(0,1fr);gap:.6rem;align-items:start;padding:.55rem;border-radius:1rem;background:var(--surface);border:1px solid var(--line)}
.gbagitem__icon{font-size:1.9rem;line-height:1}
.gbagitem__info .gname{margin:0}
.gbagitem__info .gsmall{margin:.15rem 0 0}
.gbagitem__actions{display:flex;flex-wrap:wrap;gap:.35rem;margin-top:.4rem}
.gmap{display:none}
.gstage:has(.gworld.is-live) .gmap{display:block;position:absolute;top:.6rem;right:.6rem;width:var(--gmm);aspect-ratio:1;z-index:3;cursor:pointer;touch-action:none;filter:drop-shadow(0 .3rem .6rem rgba(0,0,0,.35))}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gmap{right:auto;left:.6rem}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gplace{text-align:right}
.gstage:has(.gworld.is-live):has(.gfoe) .gmap{display:none}
.gmap svg{width:100%;height:100%;display:block}
.gtag:not(:empty){display:inline-block;margin-left:.35rem;padding:.05rem .45rem;border-radius:999px;background:var(--surface-2);border:1px solid var(--line);font-size:.75rem;font-weight:800}
.gbigmapbtn{display:none}
.gstage:has(.gworld.is-live) .gbigmapbtn{display:flex;align-items:center;justify-content:center;position:absolute;z-index:4;right:.6rem;top:calc(1.6rem + var(--gmm) + 2.75rem);min-width:2.75rem;min-height:2.75rem;padding:.3rem .7rem;border-radius:999px;border:2px solid rgba(201,247,201,.6);background:rgba(8,30,28,.78);color:var(--text);font-size:1.2rem}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gbigmapbtn{right:auto;left:.6rem}
.gbigmapbtn[aria-expanded=true]{background:var(--fern);color:#0b2c1c}
@media (max-height:32rem) and (orientation:landscape){.gstage:has(.gworld.is-live) .gbagbtn,.gstage:has(.gworld.is-live) .gbigmapbtn{top:.6rem}.gstage:has(.gworld.is-live) .gbigmapbtn{right:calc(1.1rem + var(--gmm))}.gstage:has(.gworld.is-live) .gbagbtn{right:calc(2rem + var(--gmm) + 3.25rem)}.game[data-hand=left] .gstage:has(.gworld.is-live) .gbigmapbtn{right:auto;left:calc(1.1rem + var(--gmm))}.game[data-hand=left] .gstage:has(.gworld.is-live) .gbagbtn{right:auto;left:calc(2rem + var(--gmm) + 3.25rem)}}
.gstage:has(.gworld.is-live):has(.gfoe) .gbigmapbtn,.gstage:has(.gworld.is-live):has(.gfoe) .gbigmap.is-open{display:none}
.gbigmap p{margin:0}
.gbigmap__map{width:min(100%,62vh);aspect-ratio:1;margin:0 auto;cursor:pointer;touch-action:none}
.gbigmap__map svg{width:100%;height:100%;display:block}
.gbigmap__go{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,13rem),1fr));gap:.4rem}
.gbigmap__go .gmini{justify-content:flex-start;text-align:left;white-space:normal}
.gcruise{display:none}
.gstage:has(.gworld.is-live) .gcruise{display:grid;place-items:center;position:absolute;right:calc(1.4rem + var(--gstick));bottom:calc(.8rem + var(--gbtn) * 2 + 1rem);width:var(--gbtn);height:var(--gbtn);padding:0;border-radius:1rem;border:2px solid rgba(201,247,201,.55);background:rgba(6,25,26,.62);color:#e9fff0;cursor:pointer;z-index:3;box-shadow:0 .3rem .9rem rgba(0,0,0,.3)}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gcruise{right:auto;left:calc(1.4rem + var(--gstick))}
.gstage:has(.gworld.is-live):has(.gfoe) .gcruise{display:none}
.gstage:has(.gworld.is-live) .gcruise[aria-pressed=true]{background:linear-gradient(145deg,#5fd38d,#2a9d63);border-color:#c9f7c9}
.gcruise:focus-visible{outline:3px solid var(--sun);outline-offset:2px}
.gcruise .icon{width:calc(var(--gbtn) * .48);height:calc(var(--gbtn) * .48)}
.gview{display:none}
.gstage:has(.gworld.is-live) .gview{display:grid;grid-template-columns:repeat(2,var(--gbtn));gap:.5rem;position:absolute;bottom:.8rem;right:calc(1.4rem + var(--gstick));z-index:3}
.game[data-hand=left] .gstage:has(.gworld.is-live) .gview{right:auto;left:calc(1.4rem + var(--gstick))}
.gstage:has(.gworld.is-live):has(.gfoe) .gview{display:none}
.gview__btn{display:grid;place-items:center;width:100%;aspect-ratio:1;padding:0;border-radius:1rem;border:2px solid rgba(201,247,201,.55);background:rgba(6,25,26,.62);color:#e9fff0;cursor:pointer;box-shadow:0 .3rem .9rem rgba(0,0,0,.3)}
.gview__btn:focus-visible{outline:3px solid var(--sun);outline-offset:2px}
.gview__btn:active{background:rgba(95,211,141,.55)}
.gview__btn .icon{width:calc(var(--gbtn) * .45);height:calc(var(--gbtn) * .45)}
@keyframes ghint-out{to{opacity:0;transform:translateY(.4rem)}}
/* What follows each tap */
.fx-meet .gfoe__art{animation:meet .7s var(--spring) both}
.gscene.fx-meet{overflow:hidden}
.gscene.fx-meet::before{content:"";position:absolute;inset:-10%;pointer-events:none;z-index:4;background:repeating-linear-gradient(115deg,transparent 0 9%,rgba(255,210,63,.6) 9% 12%,transparent 12% 24%);animation:intro-sweep 1s ease-out both}
.gscene.fx-meet::after{content:"!";position:absolute;inset:0;display:grid;place-items:center;pointer-events:none;z-index:4;font-size:5rem;font-weight:900;color:#ffd23f;text-shadow:0 0 1.5rem rgba(255,122,61,.9),0 .3rem .6rem rgba(0,0,0,.5);background:radial-gradient(circle,rgba(255,255,255,.55),transparent 55%);animation:intro-flash 1s ease-out both}
.fx-meet .gfoe{animation:meet .6s var(--spring) .35s both}
.gevolve{position:absolute;inset:0;z-index:5;display:flex;align-items:center;justify-content:center;gap:.6rem;pointer-events:none;font-weight:900;font-size:1.25rem;color:#fff;text-shadow:0 .15rem .4rem rgba(0,0,0,.6);background:radial-gradient(circle at 50% 55%,rgba(255,255,255,.95),rgba(255,240,180,.5) 25%,transparent 60%);animation:evolve-light 3.2s ease-out both}
.gevolve b{font-size:1.7rem;animation:versus-clash 3.2s var(--spring) both}
.gevolve__from{color:#e6f7ff;animation:evolve-from 3.2s ease-in both}
.gevolve__to{color:#ffe08a;animation:evolve-to 3.2s var(--spring) both}
@keyframes evolve-light{0%{opacity:0}15%{opacity:.35}60%{opacity:.55}69%{opacity:1}85%{opacity:.6}100%{opacity:0;visibility:hidden}}
@keyframes evolve-from{0%,55%{opacity:1;transform:none}69%,100%{opacity:0;transform:scale(.6)}}
@keyframes evolve-to{0%,66%{opacity:0;transform:scale(.4)}74%{opacity:1;transform:scale(1.25)}82%,90%{transform:scale(1)}100%{opacity:0}}
.gversus{position:absolute;left:0;right:0;top:42%;z-index:5;display:flex;align-items:center;justify-content:center;gap:.5rem;padding:.5rem;pointer-events:none;background:linear-gradient(90deg,transparent,rgba(20,30,60,.82) 18%,rgba(20,30,60,.82) 82%,transparent);font-weight:900;font-size:1.15rem;color:#fff;text-shadow:0 .15rem .3rem rgba(0,0,0,.6);animation:versus 1.8s ease-out both}
.gversus b{font-size:1.6rem;color:#ffd23f;animation:versus-clash 1.8s var(--spring) both}
.gversus__ally{animation:versus-left 1.8s var(--spring) both;color:#c9f7c9}
.gversus__foe{animation:versus-right 1.8s var(--spring) both;color:#ffb3a0}
@keyframes versus{0%,70%{opacity:1}100%{opacity:0;visibility:hidden}}
@keyframes versus-left{0%{transform:translateX(-120%);opacity:0}25%{transform:none;opacity:1}}
@keyframes versus-right{0%{transform:translateX(120%);opacity:0}25%{transform:none;opacity:1}}
@keyframes versus-clash{0%,20%{transform:scale(0) rotate(-90deg)}35%{transform:scale(1.5) rotate(10deg)}50%{transform:scale(1)}}
@keyframes intro-sweep{0%{opacity:0;transform:translateX(-55%)}30%{opacity:1}100%{opacity:0;transform:translateX(55%)}}
@keyframes intro-flash{0%{opacity:0;transform:scale(.4)}20%{opacity:1;transform:scale(1.15)}45%{transform:scale(1)}100%{opacity:0;transform:scale(1.05)}}
.fx-hit .gfoe__art{animation:hit .5s ease both}
.fx-love .gfoe__art,.fx-love .gmate:first-child .gmate__art{animation:love .8s var(--spring) both}
.fx-love::after,.fx-friend::after{content:"💚";position:absolute;left:50%;top:40%;font-size:2.5rem;animation:float-up 1.1s var(--ease) both;pointer-events:none}
.fx-friend::after{content:"💚✨💚"}
.fx-evolve .gmate.is-ready .gmate__art,.fx-evolve .gmate__art{animation:evolve 1s var(--spring)}
.fx-arrive .gplace,.fx-arrive .gteam{animation:rise .6s var(--ease) both}
.fx-arrive .gteam{animation-delay:.1s}
@keyframes meet{from{opacity:0;transform:translateX(30%) scale(.6)}}
@keyframes hit{20%{transform:translateX(-8px) rotate(-6deg);filter:brightness(2)}40%{transform:translateX(8px) rotate(5deg)}60%{transform:translateX(-4px)}}
@keyframes love{40%{transform:scale(1.15) translateY(-6%)}}
@keyframes float-up{from{opacity:0;transform:translate(-50%,10px) scale(.6)}30%{opacity:1}to{opacity:0;transform:translate(-50%,-70px) scale(1.2)}}

/* ---------- Long pages & not found ---------- */
.page-hero{position:relative;overflow:clip;padding:3rem 0 2rem;text-align:center;background:radial-gradient(70% 90% at 50% 0%,rgba(111,224,154,.2),transparent 70%)}
.page-hero .cr{width:7rem;height:7rem;margin:0 auto 1rem;display:block;animation:hop 2.8s var(--ease) infinite}
.page-hero h1{font-size:clamp(2rem,9vw,3.4rem)}
.page-hero p{max-width:40rem;margin:1rem auto 0;color:var(--muted);font-size:1.1rem}
.long{display:grid;gap:1rem;max-width:46rem;margin:0 auto;padding-bottom:4rem}
.long .card h2{font-size:1.25rem;margin:.75rem 0 .4rem}
.long .card .bubble{font-weight:900;font-size:1.1rem}
.nf{text-align:center;padding:3rem 0 5rem;display:grid;gap:1rem;justify-items:center}
.nf .cr{width:11rem;height:11rem;animation:search 3s ease-in-out infinite}
.nf h1{font-size:clamp(1.9rem,8vw,3rem)}
.nf p{color:var(--muted)}
.nf__langs{display:grid;gap:.75rem;width:100%;max-width:22rem}

/* ---------- Reveal on scroll (only once WebAssembly runs) ---------- */
.js [data-reveal]{opacity:0;transform:translateY(1.75rem) scale(.98);transition:opacity .8s var(--ease),transform .9s var(--spring);transition-delay:var(--d,0s)}
.js [data-reveal="zoom"]{transform:scale(.85)}
.js [data-reveal="tilt"]{transform:translateY(2rem) rotate(-3deg)}
.js [data-reveal].in{opacity:1;transform:none}

/* ---------- Keyframes ---------- */
@keyframes draw{from{stroke-dashoffset:1}}
@keyframes unfurl{from{stroke-dashoffset:1;opacity:.2}}
@keyframes seed{0%,60%{transform:scale(0)}}
@keyframes spin{to{transform:rotate(360deg)}}
@keyframes spin-center{to{transform:translate(-50%,-50%) rotate(360deg)}}
@keyframes rise{from{opacity:0;transform:translateY(1.25rem)}}
@keyframes letter{0%{opacity:0;transform:translateY(60%) scale(.6) rotate(-8deg)}60%{opacity:1;transform:translateY(-8%) scale(1.06)}}
@keyframes wiggle{0%,90%,100%{transform:none}94%{transform:translateY(-6%) rotate(-3deg)}97%{transform:translateY(2%) rotate(2deg)}}
@keyframes float{50%{transform:translateY(-8px)}}
@keyframes fall{to{stroke-dashoffset:-20}}
@keyframes sway{0%,100%{transform:rotate(-3deg)}50%{transform:rotate(3deg)}}
@keyframes drift{from{transform:translateX(-30vw)}to{transform:translateX(110vw)}}
@keyframes firefly{0%,100%{opacity:0;transform:translate(0,0) scale(.6)}20%{opacity:1}50%{opacity:.9;transform:translate(var(--x,20px),var(--y,-30px)) scale(1)}80%{opacity:.6}}
@keyframes sun{50%{transform:scale(1.05);box-shadow:0 0 110px 40px rgba(255,190,100,.4)}}
@keyframes skyshift{to{transform:translateY(6%);filter:hue-rotate(-18deg)}}
@keyframes ping{0%{box-shadow:0 0 0 0 rgba(111,224,154,.7)}80%,100%{box-shadow:0 0 0 12px rgba(111,224,154,0)}}
@keyframes hop{0%,100%{transform:translateY(0) scale(1,1)}10%{transform:translateY(0) scale(1.08,.92)}35%{transform:translateY(-22%) scale(.95,1.06)}55%{transform:translateY(0) scale(1.06,.94)}70%{transform:none}}
@keyframes fly{0%,100%{transform:translate(0,0)}25%{transform:translate(1.5rem,-1rem) rotate(6deg)}50%{transform:translate(-.5rem,-2rem)}75%{transform:translate(-1.5rem,-.5rem) rotate(-6deg)}}
@keyframes nudge{50%{transform:translateY(6px)}}
@keyframes nudge-up{50%{transform:translateY(-4px)}}
@keyframes marquee{to{transform:translateX(-50%)}}
@keyframes shimmer{from{background-position:0% 50%}to{background-position:100% 50%}}
@keyframes border-spin{to{--a:360deg}}
@keyframes jiggle{25%{transform:rotate(-14deg)}50%{transform:rotate(10deg)}75%{transform:rotate(-6deg)}}
@keyframes breathe{50%{box-shadow:0 10px 40px -6px rgba(111,224,154,.85)}}
@keyframes breathe-rot{0%,100%{transform:rotate(0) scale(1)}50%{transform:rotate(-12deg) scale(1.06)}}
@keyframes breathe-y{50%{transform:translateY(-3%) scale(1.02,.98)}}
@keyframes shadow{50%{transform:scale(.85);opacity:.15}}
@keyframes blink{0%,92%,100%{transform:scaleY(1)}95%{transform:scaleY(.1)}}
@keyframes wag{0%,100%{transform:rotate(-8deg)}50%{transform:rotate(10deg)}}
@keyframes ear{0%,100%{transform:rotate(0)}50%{transform:rotate(-8deg)}}
@keyframes glow{50%{transform:scale(1.18);opacity:.7}}
@keyframes flap{from{transform:rotate(-12deg)}to{transform:rotate(14deg)}}
@keyframes flicker{from{transform:scale(1,1) skewX(0)}to{transform:scale(.92,1.1) skewX(4deg)}}
@keyframes bubble{0%{transform:translateY(0) scale(.6);opacity:0}30%{opacity:1}100%{transform:translateY(-30px) scale(1.1);opacity:0}}
@keyframes zz{0%{transform:translate(0,0);opacity:0}30%{opacity:1}100%{transform:translate(8px,-18px);opacity:0}}
@keyframes snore{50%{transform:scaleY(.7)}}
@keyframes evolve{0%{transform:scale(1);filter:brightness(1)}30%{transform:scale(.7) rotate(-10deg);filter:brightness(3) drop-shadow(0 0 20px #fff)}60%{transform:scale(1.15) rotate(6deg);filter:brightness(1.6)}100%{transform:scale(1);filter:none}}
@keyframes heart{0%{opacity:0;transform:translate(-50%,0) scale(.3)}25%{opacity:1}100%{opacity:0;transform:translate(calc(-50% + var(--x)),-120px) scale(1.2) rotate(15deg)}}
@keyframes handswap{0%,40%{left:8%}50%,90%{left:46%}100%{left:8%}}
@keyframes thumb{0%,40%{left:2%}50%,90%{left:64%}100%{left:2%}}
@keyframes labelswap{0%,40%{opacity:1}45%,95%{opacity:0}100%{opacity:1}}
@keyframes flow{to{background-position:0 32px}}
@keyframes packet{0%{top:0;opacity:0}20%{opacity:1}80%{opacity:1}100%{top:100%;opacity:0}}
@keyframes pulse-scale{50%{transform:scale(1.15)}}
@keyframes wave{to{transform:translateX(-4%)}}
@keyframes peek{0%,100%{transform:translateY(40%) rotate(-10deg)}20%,70%{transform:translateY(0) rotate(-4deg)}}
@keyframes search{0%,100%{transform:translateX(-12%) rotate(-6deg)}50%{transform:translateX(12%) rotate(6deg)}}
@property --a{syntax:"<angle>";inherits:false;initial-value:0deg}
@view-transition{navigation:auto}

/* ---------- Larger screens ---------- */
@media (min-width:30rem){
  .langs{display:flex}
  .hero__cta{grid-template-columns:1fr 1fr;max-width:32rem}
  .systems{grid-template-columns:repeat(3,1fr)}
}
@media (min-width:40rem){
  .grid--2{grid-template-columns:repeat(2,1fr)}
  .stats__grid{grid-template-columns:repeat(4,1fr)}
  .quote{grid-template-columns:auto 1fr;padding:2.25rem}
  .companion{grid-template-columns:1fr 1fr;align-items:center;padding:2rem}
  .install{grid-template-columns:auto 1fr}
  .footer__platforms{grid-template-columns:repeat(3,minmax(0,1fr))}
  .footer__platforms .store:last-child{grid-column:auto}
  .footer__notice,.footer__dash,.footer__sign{grid-column:1}
  .totop{grid-row:1/span 4;align-self:start}
  .note{padding:1.5rem}
}
@media (min-width:64rem){
  body{padding-bottom:0}
  .bar{display:none}
  .nav{display:flex;gap:.25rem}
  .nav a{display:inline-flex;align-items:center;min-height:44px;padding:.4rem .75rem;border-radius:999px;text-decoration:none;font-weight:700;font-size:.92rem;color:var(--muted);transition:color .2s,background .2s}
  .nav a:hover{color:var(--text);background:var(--surface)}
  .grid--4{grid-template-columns:repeat(4,1fr)}
  .grid--3{grid-template-columns:repeat(3,1fr)}
  .systems{grid-template-columns:repeat(4,1fr)}
  .creatures{grid-template-columns:repeat(3,1fr)}
  .creature .cr{max-width:10rem}
  .hands{grid-template-columns:20rem 1fr;gap:3rem}
  .hero{padding-top:4rem}
  .buddy{width:7rem;height:7rem}
  .section{padding:6.5rem 0}
  .footer__cols{grid-template-columns:repeat(4,minmax(0,1fr))}
  .footer__apps{grid-template-columns:3fr 2fr;align-items:start}
  .footer__crew{top:auto;bottom:-1rem;right:calc(max(1rem,(100% - 72rem)/2) + 5rem);width:7rem;animation-name:peek}
  .footer__brand{grid-template-columns:1fr auto;align-items:end}
}
@media (min-width:84rem){
  .top .soon{display:inline-flex}
  .calm-btn__label{display:inline}
}
@media (hover:none){.card:hover,.creature:hover,.system:hover{transform:none}}

/* ---------- Calm: "reduce motion" or the Animations switch ---------- */
@media (prefers-reduced-motion:reduce){
  html{scroll-behavior:auto}
  *,*::before,*::after{animation:none!important;transition-duration:.01ms!important;transition-delay:0s!important}
  .js [data-reveal]{opacity:1;transform:none}
  .cloud,.firefly,.gscene.fx-meet::before,.gscene.fx-meet::after,.gversus,.gevolve{display:none}
}
html.calm{scroll-behavior:auto}
html.calm *,html.calm *::before,html.calm *::after{animation:none!important;transition:none!important}
html.calm [data-reveal]{opacity:1!important;transform:none!important}
html.calm .cloud,html.calm .firefly,html.calm .heart,html.calm .gscene.fx-meet::before,html.calm .gscene.fx-meet::after,.game.is-calm .gscene.fx-meet::before,.game.is-calm .gscene.fx-meet::after,html.calm .gversus,.game.is-calm .gversus,html.calm .gevolve,.game.is-calm .gevolve{display:none}
html.calm .road::before{--grow:1!important}
"#;
