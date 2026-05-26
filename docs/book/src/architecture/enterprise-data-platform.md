# Enterprise multi-agent data platform

This page captures the product requirements and technical design for turning
ZeroClaw into an enterprise multi-agent platform with managed enterprise
datasets. The design keeps external enterprise systems outside the normal
agent question-answering path: external data sources are read-only ingestion
inputs, and agents consume only governed datasets stored inside the platform.

## Product purpose

The platform exists to integrate and govern an enterprise's many data sources,
then make that governed knowledge usable through natural-language discussion
with specialized agents. The primary user experience is not a dashboard or a
manual reporting workflow: it is a chat-based decision workspace where business
users and agents can deeply discuss enterprise context, test assumptions,
compare evidence, and support commercial decisions.

This purpose drives three design constraints:

1. Enterprise data must be unified into managed datasets before business agents
   use it.
2. Agents must be role-specialized so discussions can combine data analysis,
   document understanding, compliance review, and decision synthesis.
3. Answers must be decision-grade: grounded in governed datasets, auditable,
   permission-aware, and explicit about evidence, uncertainty, and trade-offs.

## Goals

1. Manage many enterprise data sources from one control plane.
2. Support read-only connectors for databases, object stores, SaaS systems,
   file stores, and streaming systems.
3. Provide a chat-based workspace where users and agents can discuss enterprise
   data deeply enough to support business decisions.
4. Let an ETL-focused agent help users create datasets through natural
   language conversation.
5. Persist the result of each ETL conversation as a structured, auditable
   ingestion plan.
6. Store enterprise datasets in PostgreSQL as the only data plane available to
   business agents.
7. Support structured datasets as PostgreSQL tables.
8. Support unstructured datasets as PostgreSQL document-index tables without
   copying original files into the dataset.
9. Enforce user, agent, tenant, dataset, and source-derived access controls at
   query time.
10. Provide audit logs for source discovery, plan creation, plan approval,
   ingestion runs, dataset queries, and document-index searches.
11. Keep the existing ZeroClaw multi-agent runtime as the execution foundation
    rather than replacing it.

## Non-goals

1. Business question-answering agents must not connect directly to external
   data sources.
2. External data sources must not be writable from ZeroClaw.
3. The platform must not treat agent memory as the enterprise data store.
4. Unstructured files must not be copied into dataset storage by default.
5. ETL execution must not be an untracked, one-off model action. The ETL agent
   can design and validate plans, but repeatable ingestion is performed by an
   ingestion runtime from a persisted plan.
6. The initial unstructured data path is document indexing, not RAG. Vector
   retrieval can be added later as an optional dataset capability, but it is not
   the primary abstraction.

## Platform model

```mermaid
flowchart LR
    subgraph External["External enterprise systems"]
        DBS["Databases"]
        OBJ["Object storage"]
        FILES["File stores"]
        SAAS["SaaS systems"]
        STREAM["Streams"]
    end

    subgraph Ingestion["Governed ingestion"]
        ETLA["ETL agent"]
        PLAN["Ingestion plan"]
        RUNTIME["Ingestion runtime"]
    end

    subgraph DataPlane["Enterprise dataset plane"]
        PG["PostgreSQL"]
        STRUCT["Structured dataset tables"]
        DOCIDX["Document-index tables"]
        META["Catalog and governance metadata"]
    end

    subgraph Agents["Business agents"]
        ANALYST["Data analyst agent"]
        RESEARCH["Document analyst agent"]
        COMPLIANCE["Compliance agent"]
    end

    DBS --> RUNTIME
    OBJ --> RUNTIME
    FILES --> RUNTIME
    SAAS --> RUNTIME
    STREAM --> RUNTIME
    ETLA --> PLAN
    PLAN --> RUNTIME
    RUNTIME --> PG
    PG --> STRUCT
    PG --> DOCIDX
    PG --> META
    STRUCT --> ANALYST
    DOCIDX --> RESEARCH
    META --> COMPLIANCE
```

External systems are ingestion-only inputs. The ETL agent can discover sources,
preview limited samples, design plans, and ask for approval. Once approved, the
ingestion runtime executes the plan and writes governed datasets to
PostgreSQL. Business agents only receive dataset tools.

## Core requirements

### Data source management

The platform must support data source registration, connection testing,
catalog discovery, and read-only preview.

Required source families:

| Source family | Examples | Access mode |
|---|---|---|
| Databases | PostgreSQL, MySQL, SQL Server, Oracle, Snowflake, ClickHouse | Read-only SQL |
| Object storage | S3, MinIO, Azure Blob, GCS | Read/list only |
| File stores | NAS, SFTP, SMB, local mounted directories | Read/list only |
| SaaS systems | SharePoint, Google Drive, Confluence, Jira, Salesforce | Read-only API scopes |
| Streams | Kafka, Pulsar, NATS, Kinesis, webhooks | Consume only |

The data source catalog is not agent memory. It is platform metadata used by
the ETL agent and ingestion runtime.

### Dataset management

Datasets are the governed, internal data products that business agents can use.
Every dataset must have:

1. A stable dataset alias.
2. A dataset type.
3. A source lineage reference.
4. A schema or index definition.
5. Access policy metadata.
6. Sync and freshness metadata.
7. Audit records for all mutations and queries.

Dataset types:

| Dataset type | Storage shape | Agent access |
|---|---|---|
| Structured | PostgreSQL table or view | `dataset_query`, `dataset_schema`, `dataset_profile` |
| Document index | PostgreSQL index table plus optional side tables | `document_index_search`, `document_index_get`, `document_index_facets` |
| Stream materialization | PostgreSQL append table or compacted table | Same as structured after materialization |

### ETL agent

The platform needs a dedicated ETL agent. This agent is a configured
`[agents.<alias>]` entry with a restricted tool set for source discovery,
dataset design, plan validation, dry runs, approvals, and ingestion scheduling.

The ETL agent must be able to:

1. Understand the user's natural-language dataset request.
2. Inspect available data sources through read-only discovery tools.
3. Ask clarifying questions about keys, fields, freshness, filters,
   transformations, masking, and access policies.
4. Produce a structured ingestion plan.
5. Validate the plan against connector capabilities and dataset policy.
6. Run a bounded dry run.
7. Present a preview, data quality report, lineage summary, and risk summary.
8. Save the plan only after explicit user approval.
9. Trigger or schedule ingestion through the ingestion runtime.

The ETL agent does not become the execution engine. Its durable output is an
ingestion plan.

### Business agents

Business agents must not receive data source tools. They receive only dataset
tools, such as:

1. `dataset_list`
2. `dataset_schema`
3. `dataset_query`
4. `dataset_profile`
5. `document_index_search`
6. `document_index_get`
7. `document_index_facets`

This keeps the user conversation path behind the governed dataset boundary.

## Source-of-truth rules

The existing ZeroClaw rule against duplicate state applies directly to the
enterprise data platform.

Canonical state locations:

| Fact | Source of truth |
|---|---|
| External source definition | Data source registry row |
| Secret material | Secret store, referenced by `secret_ref` |
| Dataset definition | Dataset catalog row |
| Ingestion behavior | Persisted ingestion plan |
| Run status | Ingestion run row |
| Structured dataset contents | PostgreSQL dataset table |
| Document index contents | PostgreSQL document-index table |
| Source file contents | Original external source |
| Dataset access policy | Dataset policy table |
| Query audit trail | Audit log table |

Connector handles, agent tools, and runtime contexts must resolve these facts
from the canonical location at use time. They must not cache long-lived copies
of source credentials, dataset allowlists, or policy vectors.

## Proposed crates

The enterprise data platform should be introduced behind new crates rather
than folded into `zeroclaw-memory`.

| Crate | Responsibility |
|---|---|
| `zeroclaw-datasets` | Dataset catalog, dataset schema model, document-index model, policy checks, query API |
| `zeroclaw-ingestion` | Connectors, ingestion plans, dry runs, sync execution, run state |
| `zeroclaw-enterprise-tools` | Agent tools for ETL and dataset access |
| `zeroclaw-enterprise-gateway` | Admin APIs and UI routes for sources, datasets, plans, runs, and audit |

The names are placeholders. The key boundary is that agent memory remains
conversation memory, while enterprise datasets live in their own data plane.

## Connector traits

Data source connectors expose read-only capabilities to the ETL agent and the
ingestion runtime.

```rust
pub trait DataSourceConnector: Send + Sync {
    fn kind(&self) -> &'static str;

    async fn test_connection(&self) -> anyhow::Result<ConnectionHealth>;

    async fn discover(&self) -> anyhow::Result<SourceCatalog>;

    async fn preview(&self, request: PreviewRequest) -> anyhow::Result<PreviewResult>;

    async fn read_batch(&self, request: ReadBatchRequest) -> anyhow::Result<SourceBatch>;
}
```

Connector implementations must enforce read-only behavior in code and should
also rely on read-only external credentials.

## Ingestion plan

An ingestion plan is the durable artifact produced by the ETL agent. It is the
contract between natural-language design and repeatable execution.

Structured example:

```json
{
  "dataset": "sales_analysis",
  "dataset_type": "structured",
  "source": "crm_prod",
  "target_table": "ds_sales_analysis",
  "sync_mode": "incremental",
  "source_objects": ["customers", "orders"],
  "primary_key": ["customer_id", "order_id"],
  "watermark": {
    "column": "updated_at",
    "strategy": "greater_than_last_seen"
  },
  "transforms": [
    {
      "op": "select",
      "fields": ["customer_id", "region", "order_id", "amount", "updated_at"]
    },
    {
      "op": "mask",
      "field": "customer_email",
      "strategy": "hash"
    }
  ],
  "quality_rules": [
    {
      "field": "amount",
      "rule": "not_null"
    }
  ],
  "schedule": "0 2 * * *"
}
```

Document-index example:

```json
{
  "dataset": "legal_contract_index",
  "dataset_type": "document_index",
  "source": "s3_legal_docs",
  "index_table": "idx_legal_contract_index",
  "copy_original_file": false,
  "file_patterns": ["*.pdf", "*.docx", "*.png"],
  "extractors": ["metadata", "text", "ocr", "image_labels"],
  "fields": [
    "document_id",
    "source_uri",
    "title",
    "mime_type",
    "checksum",
    "updated_at",
    "extracted_text",
    "sections_json",
    "ocr_text",
    "image_labels_json"
  ]
}
```

Plans should have explicit lifecycle states:

1. `draft`
2. `validated`
3. `dry_run_failed`
4. `dry_run_passed`
5. `approved`
6. `active`
7. `paused`
8. `retired`

## PostgreSQL dataset storage

PostgreSQL is the governed dataset plane. A deployment can use one database or
separate databases for metadata and dataset contents, but the logical model is
the same.

Metadata tables:

```text
enterprise_data_sources
enterprise_datasets
enterprise_dataset_versions
enterprise_ingestion_plans
enterprise_ingestion_runs
enterprise_dataset_permissions
enterprise_document_indices
enterprise_document_index_fields
enterprise_query_audit_logs
```

Structured dataset tables:

```text
ds_<dataset_alias>
```

Document-index tables:

```text
idx_<dataset_alias>
```

The platform should generate table names from stable dataset identifiers, not
from display names.

## Document-index datasets

Document-index datasets represent unstructured content without copying the
original files into dataset storage. The dataset stores indexes and references
only.

Recommended index fields:

```text
document_id
dataset_id
source_uri
source_system
title
mime_type
file_size
checksum
version
author
owner
created_at
updated_at
acl_subjects
tags
language
metadata_json
extracted_text
sections_json
ocr_text
image_labels_json
thumbnail_uri
```

For images, the index can include:

```text
image_width
image_height
ocr_text
detected_objects_json
labels_json
caption
source_uri
thumbnail_uri
```

`source_uri` remains the pointer to the original enterprise system. If the
source file is deleted or access is revoked, the index row must reflect that on
the next sync and query-time policy must stop returning inaccessible records.

## ETL agent workflow

```mermaid
sequenceDiagram
    participant U as User
    participant E as ETL Agent
    participant S as Source Tools
    participant P as Plan Store
    participant R as Ingestion Runtime
    participant D as PostgreSQL Dataset Plane

    U->>E: Natural-language dataset request
    E->>S: List and discover read-only sources
    S-->>E: Catalog and limited previews
    E->>U: Clarifying questions
    U-->>E: Business rules and constraints
    E->>P: Save draft ingestion plan
    E->>R: Validate and dry run plan
    R-->>E: Preview, quality report, risk report
    E->>U: Present plan and dry-run results
    U-->>E: Approve plan
    E->>P: Mark plan approved
    E->>R: Activate or schedule ingestion
    R->>D: Write dataset table or document-index table
```

Every tool call in this workflow should include `tenant_id`, `user_id`,
`agent_alias`, `session_id`, and `purpose` so the audit trail can reconstruct
why a source was inspected or a dataset was changed.

## Access control

Dataset access checks must combine at least these inputs:

1. Tenant.
2. User identity.
3. Agent alias.
4. User groups or roles.
5. Dataset policy.
6. Source-derived ACLs, when present.
7. Purpose or task classification, when required by policy.

Access must be enforced both when querying structured datasets and when
searching document-index datasets. For document indexes, source-derived ACLs
must be part of the search predicate so inaccessible rows are never returned to
the agent.

## Tool boundary

ETL tools are only available to the ETL agent:

```text
data_source_list
data_source_test
data_source_discover
data_source_preview
ingestion_plan_create
ingestion_plan_update
ingestion_plan_validate
ingestion_plan_dry_run
ingestion_plan_approve
ingestion_plan_activate
ingestion_run_status
```

Business tools are available to business agents:

```text
dataset_list
dataset_schema
dataset_profile
dataset_query
document_index_search
document_index_get
document_index_facets
```

Business tools must not expose source credentials, connector handles, raw
source previews, or direct source reads.

## Multi-agent roles

Recommended starting agents:

| Agent | Purpose | Tool surface |
|---|---|---|
| `etl_designer` | Conversational ETL design, validation, dry runs, approvals | ETL tools |
| `data_analyst` | Structured dataset question answering | Dataset query tools |
| `document_analyst` | Document-index search and citation | Document-index tools |
| `compliance` | Policy, masking, PII, and access review | Dataset metadata and audit tools |
| `report_writer` | Final synthesis and report generation | Dataset read tools only |

The existing `delegate` tool can coordinate these roles. For example, a
frontline agent can delegate dataset construction to `etl_designer`, policy
review to `compliance`, and final analysis to `data_analyst`.

## Audit and observability

The platform must record:

1. Data source registration and update events.
2. Connection tests.
3. Source discovery and preview calls.
4. Ingestion plan drafts and revisions.
5. Plan validation and dry-run results.
6. Approval decisions.
7. Ingestion run start, progress, completion, and failure.
8. Dataset query requests and result metadata.
9. Document-index search requests and returned document ids.
10. Policy denials and masking events.

Audit records should avoid storing full sensitive result payloads. They should
store identifiers, counts, policy decisions, hashes, and redacted summaries.

## Rollout plan

### Phase 1: Minimal governed dataset loop

1. Add dataset and ingestion crates.
2. Implement PostgreSQL as the dataset plane.
3. Implement one database connector, starting with PostgreSQL.
4. Implement one document source connector, starting with local/S3-compatible
   object storage.
5. Implement persisted ingestion plans.
6. Add ETL agent tools for discovery, preview, plan creation, validation, dry
   run, and activation.
7. Add business dataset tools for structured queries and document-index search.
8. Write audit logs for every source and dataset operation.

### Phase 2: Governance hardening

1. Add tenant, user, group, role, and agent-aware access checks.
2. Add source-derived ACL propagation for document-index datasets.
3. Add masking and PII labels.
4. Add query limits, timeouts, read-only SQL validation, and result-size caps.
5. Add dataset freshness and quality reports.

### Phase 3: Connector expansion

1. Add MySQL, SQL Server, Oracle, Snowflake, and ClickHouse connectors.
2. Add SharePoint, Google Drive, Confluence, Jira, and Salesforce connectors.
3. Add Kafka, Pulsar, NATS, and webhook stream ingestion.
4. Add OCR and image-index extraction workers.

### Phase 4: Admin experience

1. Add gateway APIs for sources, datasets, plans, runs, and audit.
2. Add web dashboard views for data source management.
3. Add dataset catalog, schema, freshness, quality, and access-policy views.
4. Add plan review and approval UI.
5. Add ingestion run monitoring and retry controls.

## Open questions

1. Should enterprise dataset metadata live in the same PostgreSQL database as
   dataset tables, or should deployments be able to split metadata and data
   across separate databases?
2. Which identity provider should be the first-class source for user and group
   mapping?
3. Should plan approval require a human approval tool receipt, or should it use
   a separate admin workflow?
4. Which SQL validation strategy should be used first: parser-based allowlist,
   database role enforcement, or both?
5. Which document extraction stack should be the default for PDF, Office files,
   OCR, and image labels?
6. How much source-derived ACL state should be materialized into document-index
   tables versus resolved from the source system at query time?
