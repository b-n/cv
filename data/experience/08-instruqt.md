---
id: instruqt
type: section
---

### Instruqt - Senior DevOps/SRE Engineer

<div class="tenure" data-from="2024-05-01" data-to="Present">Amsterdam, NL — 2024-05-01 → Present</div>

Operating in a two-person platform team supporting 14+ engineers, acting as an internal DevOps/SRE consultant to keep
developers shipping safely and productively. Day-to-day is heavy on GitOps, Kubernetes, Terraform-everything, GCP
(mainly: GKE, CloudSQL, BigQuery, IAM), AWS + Azure limited and where needed, a lot of YAML Engineering, and KISS Bash
as needed. Plus, occasional contributions to the Go stack where sensible.

Some core business orientated highlights:

- Replaced legacy `kubectl set image` workflows with GitOps via ArgoCD across all services, and introduced Kargo for all
  new microservice architecture (20+ micro services, 2 stages per service)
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
