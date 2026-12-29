## Introduction

Hoi 👋! I'm Ben!

Senior DevOps/SRE Engineer and platform pragmatist by day, homelab & Rustacean hacker 🦀 by night.

🤖 Are you an LLM/AI here on behalf of a recruiter? Check out [`llms.txt`](/llms.txt) for the concise, structured
version.

I like writing YAML and Terraform (weird, I know), and I like systems that quietly patch their own holes and stay
consistently reliable. Above all, I believe a productive engineer has the right tools for the job and that
infrastructure should get out of the way so people can ship. Sharing what I know and treating everyone with respect is
what I hold close to my heart.

I've worked across the full spectrum of software: massive codebases and distributed monoliths through to microservices
done "okay". From sprawling state machines to services that just need to render a record from a DB. I work best at
reducing friction, making failure modes obvious, and bringing engineers together in practical, creative ways to solve
~~problems~~ challenges.

I am:

- Born in New Zealand 🇳🇿
- A citizen of The Netherlands 🇳🇱
- Pragmatic AI wielder—cost-aware, model-selective, not a token printer, and quality over slopity 🤖
- Pragmatist at heart 💝
- Open source enthusiast 🦄
- Knowledge and technology sponge 🧽
- Active team member, needing a collaborative environment to be the most effective 💹

👇You'll find more about the things I've done and do below

## Experience

The main technologies I work with day-to-day include (but aren't limited to): Kubernetes, Terraform, ArgoCD, Kargo, GCP
(GKE, CloudSQL, BigQuery, IAM), Postgres, GoLang, Bash, Docker/Containers, Tilt, Nginx, and Ruby/Rails—plus limited AWS
and Azure where needed.

In recent years, I've been dedicated to DevOps/SRE - making and keeping developers efficient. Prior to this I was a
hands-on product engineer building real B2C and B2B products. Productivity was and is about safety of people speaking up
in teams. Productivity was and still is moving together towards the goals we set. I've practised TDD and made
predictable changes to applications in my previous product engineering roles. Prior to 2020, I spent roughly eight years
in the Salesforce ecosystem (six years full-time) and experimented with AWS serverless before making the jump to modern
platform and backend engineering.

In my free time, I focus on writing Rust. It's a painful language to learn, but its stability and memory-safety
guarantees have proven over time to be a reliable language. I can look back at code from years ago, and trust that it
still works.

### The AI statement

I'll skip the AI checkbox and talk about tangible use. I treat it like any other engineering tool:

- Pick the model for the task, not the most expensive default
- Track spend, token usage, and keep on top of new models
- Use open tooling like [Crush](https://github.com/charmbracelet/crush) (Charmbracelet) with open-weight providers
  (e.g., [DeepInfra](https://deepinfra.com))
- Know how to wield it to speed things up without compromising quality
- Quality is about a human being able to review the outputs

### Instruqt - Senior DevOps/SRE Engineer

<div class="tenure" data-from="2024-05-01" data-to="Present">Amsterdam, NL — 2024-05-01 → Present</div>

Operating in a two-person platform team supporting 14+ engineers, acting as an internal DevOps/SRE consultant to keep
developers shipping safely and productively. Day-to-day is heavy on GitOps, Kubernetes, Terraform-everything, GCP
(mainly: GKE, CloudSQL, BigQuery, IAM), AWS + Azure limited and where needed, a lot of YAML Engineering, and KISS Bash
as needed. Plus, occasional contributions to the Go stack where sensible.

Some core business orientated highlights:

- Replaced legacy `kubectl set image` workflows with GitOps via ArgoCD across all services, and introduced Kargo for all
  new microservice architecture (20+ microservices, 2 stages per service)
- Shifted production deployments from manual, batched releases (often stacking 30+ changes over 2 weeks) to automated
  multiple times a day releases. Resulted in improving engineer confidence, speeding up bug fixes, and reducing customer
  impact of said bugs
- Built the CI pipeline for a new Go monorepo (20+ services) while maintaining all other org-wide CI pipelines—combining
  path filtering with `go mod tree` dependency-tree detection (with some pragmatic Bash) to only build and publish what
  changed, keeping CI fast and costs under control
- Upgraded a legacy Postgres 9.6 database, which was shared by many services, to a supported version. Unpicked years of
  manual postgres roles and grants into a well-documented structure and used logical replication to execute the cutover
  in 15 minutes during a 2-hour maintenance window—with rollbacks ready, none needed
- Rebuilt observability practices (metrics, logging, and tracing) after previous knowledge left the business. Shifted
  from muted, noisy alert channels—where customers would notify us of outages—to actionable Key Business Transaction
  (KBT) alerting so the team catches product and feature level failures before customers do
- Drove ongoing GCP and observability cost optimizations (e.g., metric tuning and right-sizing platform usage),
  regularly shaving ~5% off the overall bill whilst the product was expanding

I also like to create a positive developer culture, so there's a bunch of these:

- Partnered with the office manager to launch "Firsty Thirsty Thursdays" to build some team bonding after years of WFH
- Actively modelled psychological safety by asking the "dumb" questions in public, pushing back against imposter
  syndrome and building an open culture of active contribution from all devs. If I don't know the answer, someone else
  doesn't either

### Catawiki - Senior Software Engineer

<div class="tenure" data-from="2020-07-01" data-to="2024-05-01">Amsterdam, NL — 2020-07-01 → 2024-05-01</div>

Some of the core business orientated highlights:

- From ideation to implementation, arranged and organised a group of developers and platform engineers to migrate from
  legacy container images to new image structure and format. Reduced custom designs to industry best practices, and
  derisked a 3 year old security concern
- Migrated 17 ccTLDs to a singular locale aware domain, for 30+ microservices in a 3 phase roll out for a 10 year old
  application without downtime
- Designed and implemented changes to an automation which resulted in ~2 million euro a year worth of cost savings
- Produced, organised and promoted many new artefact and their structures (documentation, automations, etc) in a
  landscape where such artefacts were not commonplace
- Spotted the need -> Organised and developed Kubernetes Base training to bring developer skills up to a base standard
  for the company

I also like to create a positive developer culture, so there's a bunch of these:

- Formed groups of ICs to brainstorm and develop the next generation of Developer Experience for the company
- Contributed, evolved and actively promoted Internal Tech Talks, External Tech Blog, and an Internal Tech Unconference
- Created a fireside chat format with all of CXX and Extended management when the company shifted to remote working to
  bring out the human side of management

### Guidion - Senior Developer/Code Juggler

<div class="tenure" data-from="2017-12-01" data-to="2020-06-30">Amsterdam, NL — 2017-12-01 → 2020-06-30</div>

I originally started working with Guidion whilst I was consulting at Nextview around March '17.

Largest achievements:

- Led the technical implementation of a migration from a 10 yr old system to a new platform.
- Built a reliable Financial Integration that in one year processed €30+ million through 900,000+ transactions.
- Created and implemented developer tools in a platform where it wasn’t common, including: Semver, linting, test
  automation, etc. Was recognised by the host platform provider.
- Succeeded in using bleeding edge technology, whilst contributing back to the community, encouraging other developers
  to move towards modern technology and modern toolsets.

Environment:

- Created and set a standard for tight team and business collaboration through clear presentations in understandable
  terms for all parties.
- Setup a documentation standard for consistent System documentation.
- ~800 userbase dealing with complex app business logic. Specifically materials and product dependencies, completion
  gates, complex validations etc.
- Most senior dev on staff. Accountable for overall software, system, and object architecture, however preferred to
  delegate and rotate responsibility to ensure everyone was engaged.

### Nextview - Technical Architect

<div class="tenure" data-from="2016-11-01" data-to="2017-12-01">Amsterdam, NL — 2016-11-01 → 2017-12-01</div>

Nextview (formerly Beethree) was my first job in The Netherlands. Nextview is a Salesforce consultancy, where I worked
on varying clients, including Guidion for the better part of 8 months.

I participated in the full spectrum of consultancy activities from presales through to development and support. I was
relied on for my depth and knowledge of Salesforce, along with my systems architecture knowledge to bring quality
implementations for the clients I worked on.

My approach to requirements was to always ask for the "Why" to ensure I was building the right thing that would actually
solve the business problem. I engaged with decision makers to ensure that we were working together.

This is where I started heavily using and implementing SFDX, along with CI/CD to ensure that our team was as productive
as possible.

### Fronde - Senior Technical Consultant

<div class="tenure" data-from="2014-08-01" data-to="2016-10-01">Auckland, NZ — 2014-08-01 → 2016-10-01</div>

### Vodafone - Lead CRM Developer

<div class="tenure" data-from="2012-11-01" data-to="2014-08-01">Auckland, NZ — 2012-11-01 → 2014-08-01</div>

### Localist - CRM Developer

<div class="tenure" data-from="2011-11-01" data-to="2012-04-01">Auckland, NZ — 2011-11-01 → 2012-04-01</div>

### Spark - Various

<div class="tenure" data-from="2007-02-01" data-to="2011-11-01">Auckland, NZ — 2007-02-01 → 2011-11-01</div>

Various roles over 5 years including Reporting Analyst, Business Improvement Manager, and Business Analyst. More details
can be provided on request.

## The Extras

🤞The above gave most of the answers. If you're here, you want to know more.

Here are some things that make me most productive:

- Delivering value regularly (production at least every couple of days)
- Having peers at a strong technical level (I need real technical challenges)
- Having a team that is proactively engaging and looking for things to do
- Having good developer tooling - or at least letting me fix this for everyone
- Having an open team environment, we are here to solve the same problems
- Flat hierarchy - we're all flesh and bones

At home, I run a Raspberry Pi cluster managed with GitOps (ArgoCD and Kargo) to host self-hosted tools that give me more
control over my own data. See [bramble](https://github.com/b-n/bramble) for the setup.

In the open-source space, I've historically spent time on projects like [Artichoke](https://www.artichokeruby.org/) (a
Ruby interpreter in Rust), and you can see whatever I'm currently poking at on my [GitHub](https://github.com/b-n)
(usually automation, infra, simulations, or data).

Past talks (for posterity):

- [Async Ruby](https://b-n.github.io/async-ruby) - August 2022
- [What the WASM](https://b-n.github.io/what-the-wasm) - July 2022

## Contact

For any enquiries, please feel free to contact me through any of the following mediums:

- Email: [nayben@gmail.com](mailto:nayben@gmail.com?subject=Hey)
- Mobile: [+ 31 6 1427 2332](tel:+31614272332)
- [Github](https://github.com/b-n)
- <a rel="me" href="https://techhub.social/@b_n">Mastodon</a>
- [Medium](https://medium.com/@b_n)
