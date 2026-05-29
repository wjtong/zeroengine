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
4. Let an ETL-focused agent help users create and modify datasets entirely
   through natural language conversation.
5. Persist the facts produced by chat-based data work as auditable events,
   data activities, change sets, dataset versions, lineage, quality results,
   and policy decisions.
6. Store enterprise datasets in PostgreSQL as the only data plane available to
   business agents.
7. Support structured datasets as PostgreSQL tables.
8. Support unstructured datasets as PostgreSQL document-index tables without
   copying original files into the dataset.
9. Enforce user, agent, tenant, dataset, and source-derived access controls at
   query time.
10. Provide audit logs for source discovery, source previews, data changes,
   dataset version publication, dataset queries, and document-index searches.
11. Keep the existing ZeroClaw multi-agent runtime as the execution foundation
    rather than replacing it.

## Non-goals

1. Business question-answering agents must not connect directly to external
   data sources.
2. External data sources must not be writable from ZeroClaw.
3. The platform must not treat agent memory as the enterprise data store.
4. Unstructured files must not be copied into dataset storage by default.
5. ETL must not be modeled as a traditional user-managed pipeline object. It
   is an agent behavior that happens inside chat. The platform persists the
   resulting governance facts, not a form-like ETL object.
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

    subgraph ChatOps["Chat-native data work"]
        ETLA["ETL agent"]
        CHAT["Conversation"]
        EVENT["Agent events"]
        CHANGE["Data change sets"]
        RUNTIME["Data operation runtime"]
    end

    subgraph DataPlane["Enterprise dataset plane"]
        PG["PostgreSQL"]
        STRUCT["Structured dataset tables"]
        DOCIDX["Document-index tables"]
        VERSION["Dataset versions"]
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
    CHAT --> ETLA
    ETLA --> EVENT
    EVENT --> RUNTIME
    RUNTIME --> CHANGE
    RUNTIME --> PG
    PG --> STRUCT
    PG --> DOCIDX
    CHANGE --> VERSION
    PG --> META
    EVENT --> META
    STRUCT --> ANALYST
    DOCIDX --> RESEARCH
    META --> COMPLIANCE
```

External systems are ingestion-only inputs. The ETL agent can discover sources,
preview limited samples, ask clarifying questions, generate transformations,
request approval, and apply data changes through governed tools. The durable
boundary is not an ETL run; it is the set of chat-linked events and data
changes that produced a dataset version. Business agents only receive dataset
tools.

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
the ETL agent and data operation runtime.

The first persisted implementation exposes gateway APIs under
`/api/enterprise/*`. The backend connector registry is the source of truth for
connector options, field requirements, and execution capabilities; the web UI
renders that registry instead of maintaining a separate connector list. Data
source registrations are stored in the gateway enterprise metadata database
under `config.data_dir`, with secret fields stored only as references.

The initial execution path implements read-only connector operations at the
gateway boundary. PostgreSQL supports connection testing, schema discovery,
and bounded preview when its password reference resolves through the local
secret resolver. Other connector types validate registration metadata and
return explicit driver-capability responses until their drivers are enabled.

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

### Data asset object definitions

These are managed assets, not chat events. The canonical in-code field
definitions live in `crates/zeroclaw-enterprise-data/src/assets.rs`, with
dataset version records defined alongside change sets in
`crates/zeroclaw-enterprise-data/src/governance.rs`.

The first implementation slice includes:

1. `DataSource` and `DataSourceConnection` for read-only source registration.
2. `Dataset` and `DatasetTable` for governed PostgreSQL dataset assets.
3. `SourceDocumentRef`, `DocumentIndex`, and `DocumentIndexEntry` for
   unstructured data indexes that reference original files instead of copying
   them.

`Dataset` is the governed business asset. `DatasetTable` is the physical or
logical PostgreSQL table belonging to a dataset version. Document-index
datasets keep references and index rows, not copied source files.

### Chat-native ETL agent

The platform needs a dedicated ETL agent. This agent is a configured
`[agents.<alias>]` entry with a restricted tool set for source discovery,
dataset design, bounded previews, transformation generation, approvals, data
change application, lineage recording, and quality checks.

The ETL agent must be able to:

1. Understand the user's natural-language dataset request.
2. Inspect available data sources through read-only discovery tools.
3. Ask clarifying questions about keys, fields, freshness, filters,
   transformations, masking, and access policies.
4. Generate transformation SQL or code through governed tools.
5. Validate proposed changes against connector capabilities and dataset
   policy.
6. Run bounded previews and dry evaluations without creating a durable dataset
   version.
7. Present preview results, data quality findings, lineage summary, and risk
   summary.
8. Apply data changes only after explicit approval when policy requires it.
9. Record every source inspection, transformation, approval, data change,
   quality result, and lineage edge as append-only governance facts.

The ETL agent does not become a traditional pipeline designer. There is no
user-managed `EtlPlan`, `EtlJob`, or `EtlRun` object in the first-class product
model. ETL is the behavior of an agent inside a conversation. The durable
outputs are events, activities, data change sets, dataset versions, lineage,
quality results, and audit records.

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
| External source connection settings | Data source connection row |
| Secret material | Secret store, referenced by `secret_ref` |
| Dataset definition | Dataset catalog row |
| Conversation context | Conversation and message rows |
| Agent action fact | Agent event row |
| Data operation fact | Data activity row |
| Dataset mutation | Data change set row |
| Dataset version | Dataset version row |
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
| `zeroclaw-data-sources` | Read-only connector registry, source discovery, bounded previews, source capability model |
| `zeroclaw-data-governance` | Conversation-linked events, data activities, change sets, lineage, quality, audit, policy decisions |
| `zeroclaw-enterprise-tools` | Agent tools for source discovery, data changes, dataset access, lineage, and quality reports |
| `zeroclaw-enterprise-gateway` | Admin APIs and UI routes for sources, datasets, versions, policies, lineage, quality, and audit |

The names are placeholders. The key boundary is that agent memory remains
conversation memory, while enterprise datasets live in their own data plane.

## Connector traits

Data source connectors expose read-only capabilities to the ETL agent and the
data operation runtime.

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

## Chat-native governance objects

ETL does not have its own user-managed lifecycle object. The system records
what happened during chat as append-only governance facts. These facts let the
platform reconstruct source usage, approval, generated transformations, data
changes, lineage, quality, and dataset versions without forcing users to manage
traditional ETL jobs. The canonical in-code field definitions live in
`crates/zeroclaw-enterprise-data/src/governance.rs`.

### Conversation

The conversation is the long-lived workspace where users and agents discuss
business context and data changes. A conversation can contain many unrelated
questions, partial attempts, reversals, and multiple dataset modifications.

### ConversationMessage

Messages are the human-readable turns that caused or explained the work. Large
message bodies should live in the existing message/content store and be
referenced from governance rows rather than duplicated into every audit object.

### AgentEvent

An agent event is a small, auditable fact about something an agent did or
attempted during chat. It deliberately avoids becoming a coarse `AgentRun`
boundary because chat sessions may span many turns and many data changes.

Recommended event types:

```text
intent_interpreted
source_metadata_read
source_sample_read
dataset_query
document_index_lookup
data_transform_generated
data_change_applied
quality_check
lineage_recorded
approval_requested
approval_granted
approval_rejected
agent_delegated
```

### DataActivity

Data activity records the governance-level meaning of an event: which actor did
what to which source, dataset, version, or document index, and what policy
decision allowed or denied it.

Recommended activity types:

```text
inspect_source
sample_source
create_dataset
modify_dataset
refresh_dataset
index_documents
query_dataset
validate_dataset
publish_dataset_version
rollback_dataset_version
```

### DataChangeSet

A data change set is the durable boundary for a dataset mutation. Chat does not
need a run boundary, but every change to governed dataset contents or index
contents must produce exactly one change set and, when successful, one new
dataset version.

Recommended change types:

```text
create_dataset
append_rows
replace_rows
transform_dataset
refresh_dataset
index_documents
repair_schema
rollback_version
```

### DatasetVersion

Dataset versions are the result boundary. A version is what business agents
query and what decisions cite. Versions are created by change sets, not by
traditional ETL runs.

Version status values:

```text
draft
validating
published
quarantined
retired
rolled_back
```

## PostgreSQL dataset storage

PostgreSQL is the governed dataset plane. A deployment can use one database or
separate databases for metadata and dataset contents, but the logical model is
the same.

Metadata tables:

```text
enterprise_data_sources
enterprise_datasets
enterprise_dataset_versions
enterprise_conversations
enterprise_conversation_messages
enterprise_agent_events
enterprise_data_activities
enterprise_data_change_sets
enterprise_lineage_edges
enterprise_data_quality_results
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

## Chat-native data workflow

```mermaid
sequenceDiagram
    participant U as User
    participant C as Conversation
    participant E as ETL Agent
    participant S as Source Tools
    participant G as Governance Log
    participant R as Data Operation Runtime
    participant D as PostgreSQL Dataset Plane

    U->>E: Natural-language dataset request
    U->>C: Message stored
    E->>S: List and discover read-only sources
    S-->>E: Catalog and limited previews
    E->>G: Record source inspection events
    E->>U: Clarifying questions
    U-->>E: Business rules and constraints
    E->>R: Generate and validate transformation
    R-->>E: Preview, quality report, risk report
    E->>G: Record generated transform and quality events
    E->>U: Present proposed data change
    U-->>E: Approve or revise in chat
    E->>G: Record approval activity
    E->>R: Apply approved data change
    R->>D: Write dataset table or document-index table
    R->>G: Record change set, version, lineage, and audit
```

Every tool call in this workflow should include `tenant_id`, `user_id`,
`agent_alias`, `conversation_id`, `message_id`, and `purpose` so the audit
trail can reconstruct why a source was inspected or a dataset was changed.

The same conversation may later modify the dataset again. Each mutation creates
a new `DataChangeSet` and `DatasetVersion`; it does not create a new ETL object
that users must manage.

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
data_transform_generate
data_transform_validate
data_change_preview
data_change_request_approval
data_change_apply
data_activity_record
lineage_record
quality_check_run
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
| `etl_designer` | Chat-native dataset creation, data changes, validation, approvals | Source and data change tools |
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
4. Conversation messages that requested, revised, or approved data work.
5. Agent events for interpretation, generation, validation, and delegation.
6. Data activities and policy decisions.
7. Data change sets and dataset version publication.
8. Lineage edges and quality results.
9. Dataset query requests and result metadata.
10. Document-index search requests and returned document ids.
11. Policy denials and masking events.

Audit records should avoid storing full sensitive result payloads. They should
store identifiers, counts, policy decisions, hashes, and redacted summaries.

## Rollout plan

### Phase 1: Minimal governed dataset loop

1. Add dataset, data source, and data governance crates.
2. Implement PostgreSQL as the dataset plane.
3. Implement one database connector, starting with PostgreSQL.
4. Implement one document source connector, starting with local/S3-compatible
   object storage.
5. Implement conversation-linked `AgentEvent`, `DataActivity`,
   `DataChangeSet`, and `DatasetVersion` records.
6. Add ETL agent tools for discovery, preview, transformation generation,
   validation, approval capture, data change application, lineage recording,
   and quality checks.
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

1. Add gateway APIs for sources, datasets, versions, governance events,
   policies, lineage, quality, and audit.
2. Add web dashboard views for data source management.
3. Add dataset catalog, schema, freshness, quality, and access-policy views.
4. Add conversation-linked approval review UI.
5. Add data change timeline, version diff, rollback, and audit views.

## Open questions

1. Should enterprise dataset metadata live in the same PostgreSQL database as
   dataset tables, or should deployments be able to split metadata and data
   across separate databases?
2. Which identity provider should be the first-class source for user and group
   mapping?
3. Which data change types require explicit human approval in chat, and which
   can be applied automatically under policy?
4. Which SQL validation strategy should be used first: parser-based allowlist,
   database role enforcement, or both?
5. Which document extraction stack should be the default for PDF, Office files,
   OCR, and image labels?
6. How much source-derived ACL state should be materialized into document-index
   tables versus resolved from the source system at query time?
7. How long should conversation messages and generated transformation artifacts
   be retained for regulated tenants?
