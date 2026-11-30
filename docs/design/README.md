# Design

| File | What it is |
|---|---|
| [STATUS.md](STATUS.md) | What is built, what was verified against Apigee and what was assumed, and the known gaps. |
| [DESIGN.md](DESIGN.md) | The design and build plan: rules for file size and reuse, design patterns, the reusable kit, crate layout, order of work. |
| [walkthrough.mp4](walkthrough.mp4) | Two-minute video of the design (1080p, on-screen captions, no audio). |
| [walkthrough.html](walkthrough.html) | The same walkthrough as an animated page with play, seek and chapter controls. Open it in a browser. |
| [walkthrough-scenes.png](walkthrough-scenes.png) | One still from each part of the walkthrough. |
| [how-apigee-works.mp4](how-apigee-works.mp4) | Video of how Apigee itself works, from its published documentation, ending with how each part maps to this gateway (2 min 47 s, captions, no audio). |
| [how-apigee-works.html](how-apigee-works.html) | The same as an animated page. |
| [how-apigee-works-scenes.png](how-apigee-works-scenes.png) | One still from each part. |
| [gateway-vs-apigee-example.html](gateway-vs-apigee-example.html) | An example metrics view: measured gateway figures beside editable placeholder values for Apigee. The Apigee column is not measured. |
| [STATUS.md](STATUS.md) | What is built, what was verified or assumed, and the known gaps. |
| [architecture.dc.html](architecture.dc.html) | Source of the architecture diagram from the design canvas. It needs the canvas editor to render. |

The walkthrough describes the planned design. Built so far: the condition
language and message templates (`crates/gw-expr`) and the shared value and
element types (`crates/gw-core`).

![Stills from the walkthrough](walkthrough-scenes.png)
