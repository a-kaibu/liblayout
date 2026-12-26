# Night Shift / liblayout

160 lines excluding blank lines and comments.

## [titles.html](media/orbit/titles.html) (49 lines)

```html
<style>
  main { display: grid; grid-template-columns: 1fr; grid-template-rows: 1fr; }
  video { object-fit: cover; }
  h1, p, #bar { position: absolute; z-index: 2; }
  h1 { width: 510px; height: 250px; top: 168px; font-size: 184px; font-family: Impact; color: #f8f8ed; }
  #first { left: 195px; animation: rise 3s ease-in-out; }
  #last { left: 666px; animation: fall 3s ease-in-out; color: #d7ff44; }
  p { left: 487px; top: 425px; width: 460px; height: 35px; font-family: Consolas; font-size: 20px; animation: credit 3s ease-in-out; }
  #bar { z-index: 4; top: 0px; height: 600px; animation: sweep 3s ease-in-out; }
  @keyframes rise {
    from { opacity: 0; transform: translateY(134px); }
    16% { opacity: 1; transform: translateY(0); }
    27% { opacity: 1; }
    78% { opacity: 1; }
    90% { opacity: 1; transform: translateX(-90px); }
    to { opacity: 0; transform: translateX(-180px); }
  }
  @keyframes fall {
    from { opacity: 0; transform: translateY(-140px); }
    16% { opacity: 0.7; transform: translateY(-30px); }
    27% { opacity: 1; }
    78% { opacity: 1; }
    90% { opacity: 1; transform: translateX(55px); }
    to { opacity: 0; transform: translateX(100px); }
  }
  @keyframes credit {
    from { opacity: 0; }
    16% { opacity: 0; transform: translateY(15px); }
    27% { opacity: 1; }
    78% { opacity: 1; }
    90% { opacity: 0; }
    to { opacity: 0; }
  }
  @keyframes sweep {
    from { width: 1px; opacity: 0; }
    16% { width: 1px; opacity: 0; }
    27% { width: 1px; opacity: 0; }
    78% { width: 1px; opacity: 0; }
    90% { width: 20px; opacity: 1; }
    to { width: 1280px; opacity: 1; }
  }
</style>
<main>
  <video input="earth" />
  <video id="bar" input="lime" />
  <h1 id="first">NIGHT</h1>
  <h1 id="last">SHIFT</h1>
  <p>E A R T H   /   F R O M   I S S</p>
</main>
```

## [cities.html](media/orbit/cities.html) (54 lines)

```html
<style>
  main { display: grid; grid-template-rows: 1fr; animation: split 3s ease-in-out; }
  section { display: grid; grid-template-columns: 1fr; gap: 6px; animation: stack 3s ease-in-out; }
  video { object-fit: cover; }
  #card { z-index: 1; position: absolute; top: 0px; height: 600px; animation: card 3s ease-in-out; }
  h1, p { position: absolute; color: #0c1117; left: 36px; z-index: 2; animation: caption 3s ease-in-out; }
  h1 { font-size: 116px; font-family: Impact; width: 374px; height: 158px; }
  p { font-size: 20px; font-family: Consolas; width: 380px; height: 32px; }
  @keyframes split {
    from { grid-template-columns: 1fr 1fr; gap: 6px; }
    14% { grid-template-columns: 1fr 1fr; gap: 6px; }
    24% { grid-template-columns: 1fr 1fr; gap: 6px; }
    55% { grid-template-columns: 3fr 2fr; gap: 6px; }
    67% { grid-template-columns: 3fr 2fr; gap: 6px; }
    80% { grid-template-columns: 1fr 2fr; gap: 6px; }
    to { grid-template-columns: 1fr 2fr; gap: 6px; }
  }
  @keyframes stack {
    from { grid-template-rows: 3fr 1fr; }
    14% { grid-template-rows: 2fr 1fr; }
    24% { grid-template-rows: 1fr 1fr; }
    55% { grid-template-rows: 1fr 2fr; }
    67% { grid-template-rows: 1fr 2fr; }
    80% { grid-template-rows: 2fr 1fr; }
    to { grid-template-rows: 3fr 1fr; }
  }
  @keyframes card {
    from { width: 1280px; }
    14% { width: 416px; }
    24% { width: 416px; }
    55% { width: 416px; }
    67% { width: 416px; }
    80% { width: 8px; }
    to { width: 8px; }
  }
  @keyframes caption {
    from { opacity: 0; transform: translateX(150px); }
    14% { opacity: 1; }
    24% { opacity: 1; }
    55% { opacity: 1; }
    67% { opacity: 0; transform: translateY(-28px); }
    80% { opacity: 0; }
    to { opacity: 0; }
  }
</style>
<main>
  <video input="coast" />
  <section><video input="lights" /><video input="clouds" /></section>
  <video input="lime" id="card" />
  <p style="top: 34px">01   /   WEST COAST</p>
  <h1 style="top: 162px">CITY</h1>
  <h1 style="top: 263px">LIGHTS</h1>
  <p style="top: 534px">19 AUG 2011      ISS 028</p>
</main>
```

## [pulse.html](media/orbit/pulse.html) (13 lines)

```html
<style>
  main { display: grid; grid-template-rows: 1fr; gap: 6px; animation: cut 1500ms ease-out; }
  video { object-fit: cover; }
  @keyframes cut {
    from { grid-template-columns: 10fr 1fr 1fr; }
    31%  { grid-template-columns: 10fr 1fr 1fr; }
    35%  { grid-template-columns: 1fr 10fr 1fr; }
    64%  { grid-template-columns: 1fr 10fr 1fr; }
    68%  { grid-template-columns: 1fr 1fr 10fr; }
    to   { grid-template-columns: 1fr 1fr 10fr; }
  }
</style>
<main><video input="a" /><video input="b" /><video input="c" /></main>
```

## [aurora.html](media/orbit/aurora.html) (26 lines)

```html
<style>
  main { display: grid; grid-template-columns: 1fr; animation: reveal 3s ease-in-out; }
  video { object-fit: cover; }
  h1, p { position: absolute; z-index: 1; left: 52px; animation: glide 3s ease-in-out; }
  h1 { top: 338px; width: 700px; height: 198px; font-family: Impact; font-size: 146px; }
  p { top: 510px; width: 650px; height: 40px; font-family: Consolas; font-size: 23px; color: #d7ff44; }
  @keyframes reveal {
    from { grid-template-rows: 1fr 1fr; gap: 8px; }
    20%  { grid-template-rows: 1fr 2fr; gap: 8px; }
    36%  { grid-template-rows: 1px 1fr; gap: 0px; }
    83%  { grid-template-rows: 1px 1fr; gap: 0px; }
    to   { grid-template-rows: 1fr 3fr; gap: 8px; }
  }
  @keyframes glide {
    from { opacity: 0; }
    20% { opacity: 0; transform: translateX(220px); }
    36% { opacity: 1; }
    83% { opacity: 1; }
    to { opacity: 0; transform: translateY(-44px); }
  }
</style>
<main>
  <video input="arc" /><video input="curtain" />
  <h1>AURORA</h1>
  <p>02   /   AUSTRALIS      17 SEP 2011</p>
</main>
```

## [dawn.html](media/orbit/dawn.html) (18 lines)

```html
<style>
  main { display: grid; grid-template-columns: 1fr; grid-template-rows: 1fr; }
  video { object-fit: cover; }
  h1, p { position: absolute; z-index: 2; animation: endcard 3s ease-in-out; }
  h1 { top: 184px; left: 213px; width: 920px; height: 245px; font-family: Impact; font-size: 180px; color: #fffdf4; }
  p { top: 426px; left: 411px; width: 660px; height: 38px; font-family: Consolas; font-size: 21px; color: #d7ff44; }
  @keyframes endcard {
    from { opacity: 0; transform: translateY(56px); }
    23% { opacity: 1; }
    76% { opacity: 1; }
    to { opacity: 0; transform: translateY(-28px); }
  }
</style>
<main>
  <video input="dawn" />
  <h1>FIRST LIGHT</h1>
  <p>03   /   DAWN      FOOTAGE  NASA  ·  ISS</p>
</main>
```
