import {
  createEnterpriseDataSource,
  deleteEnterpriseDataSource,
  getEnterpriseConnectors,
  getEnterpriseDataSources,
  testEnterpriseDataSource,
  updateEnterpriseDataSource,
  type EnterpriseConnector,
  type EnterpriseConnectorCategory,
  type EnterpriseConnectorField,
  type EnterpriseDataSource,
} from '@/lib/api';
import type { LucideIcon } from 'lucide-react';
import {
  AlertCircle,
  Boxes,
  CheckCircle2,
  Cloud,
  Database,
  Eye,
  FileText,
  LockKeyhole,
  Pencil,
  Plus,
  Radio,
  RefreshCw,
  Server,
  ShieldCheck,
  Trash2,
  X,
} from 'lucide-react';
import { useCallback, useEffect, useMemo, useState } from 'react';

interface DataSourceForm {
  name: string;
  connectorId: string;
  environment: string;
  owner: string;
  policy: string;
  description: string;
  params: Record<string, string>;
}

const categoryLabels: Record<EnterpriseConnectorCategory, string> = {
  relational: 'Relational DB',
  big_data: 'Big data',
  object_storage: 'Object storage',
  file_storage: 'File storage',
  saas: 'SaaS app',
  stream: 'Stream',
};

const categoryIcons: Record<EnterpriseConnectorCategory, LucideIcon> = {
  relational: Database,
  big_data: Boxes,
  object_storage: Cloud,
  file_storage: FileText,
  saas: Server,
  stream: Radio,
};

const categoryOrder: EnterpriseConnectorCategory[] = [
  'relational',
  'big_data',
  'object_storage',
  'file_storage',
  'saas',
  'stream',
];

const emptyForm: DataSourceForm = {
  name: '',
  connectorId: '',
  environment: 'Production',
  owner: '',
  policy: 'Read-only',
  description: '',
  params: {},
};

export default function DataSources() {
  const [connectors, setConnectors] = useState<EnterpriseConnector[]>([]);
  const [dataSources, setDataSources] = useState<EnterpriseDataSource[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [form, setForm] = useState<DataSourceForm>(emptyForm);
  const [modalOpen, setModalOpen] = useState(false);
  const [editingSource, setEditingSource] = useState<EnterpriseDataSource | null>(null);
  const [selectedSourceId, setSelectedSourceId] = useState<string | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<EnterpriseDataSource | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [testingId, setTestingId] = useState<string | null>(null);
  const [deletingId, setDeletingId] = useState<string | null>(null);

  const selectedConnector = connectors.find((connector) => connector.id === form.connectorId) ?? connectors[0] ?? null;
  const selectedSource = dataSources.find((source) => source.id === selectedSourceId) ?? dataSources[0] ?? null;

  const fetchData = useCallback(() => {
    setLoading(true);
    setError(null);
    Promise.all([getEnterpriseConnectors(), getEnterpriseDataSources()])
      .then(([nextConnectors, nextSources]) => {
        setConnectors(nextConnectors);
        setDataSources(nextSources);
        setSelectedSourceId((current) => current ?? nextSources[0]?.id ?? null);
        setForm((current) => ({
          ...current,
          connectorId: current.connectorId || nextConnectors[0]?.id || '',
        }));
      })
      .catch((err) => setError(err.message))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    fetchData();
  }, [fetchData]);

  const metrics = useMemo(
    () => [
      { label: 'Registered sources', value: String(dataSources.length) },
      {
        label: 'Healthy connections',
        value: String(dataSources.filter((source) => source.status === 'healthy').length),
      },
      { label: 'Source previews today', value: '0' },
      { label: 'Policy denials', value: '0' },
    ],
    [dataSources],
  );

  const openModal = () => {
    const connector = connectors[0] ?? null;
    setForm({
      ...emptyForm,
      connectorId: connector?.id || '',
      params: connector ? defaultParamsForConnector(connector) : {},
    });
    setEditingSource(null);
    setFormError(null);
    setNotice(null);
    setModalOpen(true);
  };

  const openEditModal = (source: EnterpriseDataSource) => {
    setEditingSource(source);
    setSelectedSourceId(source.id);
    setForm({
      name: source.name,
      connectorId: source.connector_id,
      environment: source.environment,
      owner: source.owner,
      policy: source.policy,
      description: source.description,
      params: { ...source.params },
    });
    setFormError(null);
    setNotice(null);
    setModalOpen(true);
  };

  const closeModal = () => {
    setModalOpen(false);
    setEditingSource(null);
    setFormError(null);
    setSubmitting(false);
  };

  const selectConnector = (connectorId: string) => {
    const connector = connectors.find((item) => item.id === connectorId) ?? null;
    setForm((current) => ({
      ...current,
      connectorId,
      params: connector ? defaultParamsForConnector(connector) : {},
    }));
    setFormError(null);
  };

  const updateParam = (key: string, value: string) => {
    setForm((current) => ({
      ...current,
      params: {
        ...current.params,
        [key]: value,
      },
    }));
  };

  const saveDataSource = async () => {
    if (!selectedConnector) {
      setFormError('Connector catalog is not loaded.');
      return;
    }
    if (!form.name.trim()) {
      setFormError('Name is required.');
      return;
    }

    const missingField = selectedConnector.fields.find((field) => field.required && !form.params[field.key]?.trim());
    if (missingField) {
      setFormError(`${missingField.label} is required for ${selectedConnector.label}.`);
      return;
    }

    setSubmitting(true);
    setFormError(null);
    try {
      const body = {
        name: form.name.trim(),
        connector_id: form.connectorId,
        environment: form.environment.trim() || 'Production',
        owner: form.owner.trim(),
        policy: form.policy.trim() || 'Read-only',
        description: form.description.trim(),
        params: trimParams(form.params),
      };
      const saved = editingSource
        ? await updateEnterpriseDataSource(editingSource.id, body)
        : await createEnterpriseDataSource(body);
      setDataSources((items) =>
        editingSource
          ? items.map((item) => (item.id === saved.id ? saved : item))
          : [saved, ...items],
      );
      setSelectedSourceId(saved.id);
      setNotice(editingSource ? 'Data source updated.' : 'Data source created.');
      closeModal();
    } catch (err) {
      setFormError(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const deleteSource = async () => {
    if (!deleteTarget) return;
    setDeletingId(deleteTarget.id);
    setNotice(null);
    try {
      await deleteEnterpriseDataSource(deleteTarget.id);
      setDataSources((items) => items.filter((item) => item.id !== deleteTarget.id));
      setSelectedSourceId((current) => (current === deleteTarget.id ? null : current));
      setNotice('Data source deleted.');
      setDeleteTarget(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setDeletingId(null);
    }
  };

  const runTest = async (source: EnterpriseDataSource) => {
    setTestingId(source.id);
    try {
      const result = await testEnterpriseDataSource(source.id);
      setDataSources((items) =>
        items.map((item) =>
          item.id === source.id
            ? {
                ...item,
                status: result.status,
                last_test_status: result.status,
                last_test_message: result.message,
              }
            : item,
        ),
      );
    } catch (err) {
      setDataSources((items) =>
        items.map((item) =>
          item.id === source.id
            ? {
                ...item,
                status: 'failed',
                last_test_status: 'failed',
                last_test_message: err instanceof Error ? err.message : String(err),
              }
            : item,
        ),
      );
    } finally {
      setTestingId(null);
    }
  };

  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6 animate-fade-in">
      <header className="flex flex-col gap-4 lg:flex-row lg:items-start lg:justify-between">
        <div className="flex items-start gap-4 min-w-0">
          <div
            className="h-12 w-12 rounded-xl flex items-center justify-center shrink-0"
            style={{ background: 'var(--pc-accent-glow)' }}
          >
            <Database className="h-6 w-6" style={{ color: 'var(--pc-accent)' }} />
          </div>
          <div className="min-w-0">
            <p
              className="text-[11px] font-semibold uppercase tracking-wider mb-1"
              style={{ color: 'var(--pc-text-muted)' }}
            >
              Enterprise data
            </p>
            <h1 className="text-2xl font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
              Data Sources
            </h1>
            <p className="text-sm mt-2 max-w-3xl" style={{ color: 'var(--pc-text-muted)' }}>
              Register persisted read-only source connections before chat-driven data work turns them into governed datasets.
            </p>
          </div>
        </div>
        <div className="flex items-center gap-2">
          <button type="button" onClick={fetchData} className="btn-icon" title="Refresh data sources">
            <RefreshCw className="h-4 w-4" />
          </button>
          <button
            type="button"
            onClick={openModal}
            disabled={connectors.length === 0}
            className="btn-electric inline-flex items-center justify-center gap-2 px-4 py-2 rounded-xl text-sm shrink-0 disabled:opacity-50"
          >
            <Plus className="h-4 w-4" />
            New data source
          </button>
        </div>
      </header>

      {error && (
        <div className="rounded-xl border px-4 py-3 text-sm flex items-center gap-2" style={{ borderColor: 'var(--color-status-error)', color: 'var(--color-status-error)' }}>
          <AlertCircle className="h-4 w-4" />
          {error}
        </div>
      )}
      {notice && (
        <div className="rounded-xl border px-4 py-3 text-sm flex items-center gap-2" style={{ borderColor: 'var(--color-status-success)', color: 'var(--color-status-success)' }}>
          <CheckCircle2 className="h-4 w-4" />
          {notice}
        </div>
      )}

      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        {metrics.map((metric) => (
          <div
            key={metric.label}
            className="rounded-xl border px-4 py-3"
            style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}
          >
            <div className="text-2xl font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
              {metric.value}
            </div>
            <div className="text-xs mt-1" style={{ color: 'var(--pc-text-muted)' }}>
              {metric.label}
            </div>
          </div>
        ))}
      </div>

      {loading ? (
        <div className="rounded-xl border px-6 py-10 text-center" style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}>
          <RefreshCw className="h-6 w-6 mx-auto animate-spin" style={{ color: 'var(--pc-accent)' }} />
          <p className="text-sm mt-3" style={{ color: 'var(--pc-text-muted)' }}>Loading data sources...</p>
        </div>
      ) : dataSources.length === 0 ? (
        <div
          className="rounded-xl border-2 border-dashed px-6 py-10 text-center"
          style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}
        >
          <div
            className="h-12 w-12 rounded-xl mx-auto mb-4 flex items-center justify-center"
            style={{ background: 'var(--pc-accent-glow)' }}
          >
            <Database className="h-6 w-6" style={{ color: 'var(--pc-accent)' }} />
          </div>
          <h2 className="text-base font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
            No data sources registered
          </h2>
          <p className="text-sm mt-2 max-w-2xl mx-auto" style={{ color: 'var(--pc-text-muted)' }}>
            Add Oracle, PostgreSQL, Kafka, S3, Hive, Iceberg, SaaS, or file connectors. Source registrations persist
            in the gateway enterprise metadata store.
          </p>
          <button
            type="button"
            onClick={openModal}
            disabled={connectors.length === 0}
            className="btn-electric inline-flex items-center justify-center gap-2 px-4 py-2 rounded-xl text-sm mt-6 disabled:opacity-50"
          >
            <Plus className="h-4 w-4" />
            Add data source
          </button>
        </div>
      ) : (
        <div
          className="rounded-xl border overflow-x-auto"
          style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}
        >
          <div className="min-w-[1080px]">
            <div
              className="grid grid-cols-[1.2fr_0.7fr_0.75fr_0.9fr_1fr_1fr] gap-4 px-5 py-3 border-b text-xs font-semibold uppercase tracking-wider"
              style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-muted)' }}
            >
              <span>Source</span>
              <span>Connector</span>
              <span>Environment</span>
              <span>Owner / Access</span>
              <span>Connection</span>
              <span>Last test</span>
            </div>
            <div className="divide-y" style={{ borderColor: 'var(--pc-border)' }}>
              {dataSources.map((source) => {
                const connector = connectors.find((item) => item.id === source.connector_id);
                const Icon = connector ? categoryIcons[connector.category] : Database;
                return (
                  <div
                    key={source.id}
                    className="grid grid-cols-[1.2fr_0.7fr_0.75fr_0.9fr_1fr_1fr] gap-4 px-5 py-4 items-center"
                    style={{ background: selectedSourceId === source.id ? 'rgba(255, 255, 255, 0.03)' : undefined }}
                  >
                    <div className="flex items-center gap-3 min-w-0">
                      <div className="h-9 w-9 rounded-xl flex items-center justify-center shrink-0" style={{ background: 'var(--pc-accent-glow)' }}>
                        <Icon className="h-4 w-4" style={{ color: 'var(--pc-accent)' }} />
                      </div>
                      <div className="min-w-0">
                        <div className="text-sm font-medium truncate" style={{ color: 'var(--pc-text-primary)' }}>
                          {source.name}
                        </div>
                        <div className="text-xs truncate" style={{ color: 'var(--pc-text-muted)' }}>
                          Updated {formatDate(source.updated_at)}
                        </div>
                      </div>
                    </div>
                    <div className="text-sm truncate" style={{ color: 'var(--pc-text-muted)' }}>
                      {connector?.label ?? source.connector_id}
                    </div>
                    <div className="text-sm truncate" style={{ color: 'var(--pc-text-muted)' }}>
                      {source.environment}
                    </div>
                    <div className="min-w-0">
                      <div className="text-sm truncate" style={{ color: 'var(--pc-text-muted)' }}>
                        {source.owner || 'Unassigned'}
                      </div>
                      <div className="inline-flex items-center gap-1 text-xs" style={{ color: 'var(--pc-text-faint)' }}>
                        <LockKeyhole className="h-3.5 w-3.5" />
                        {source.policy}
                      </div>
                    </div>
                    <div className="text-xs truncate" style={{ color: 'var(--pc-text-muted)' }}>
                      {connectionSummary(source, connector)}
                    </div>
                    <div className="min-w-0">
                      <div className="text-xs truncate" style={{ color: testColor(source.last_test_status ?? source.status) }}>
                        {source.last_test_message ?? source.status}
                      </div>
                      <div className="flex items-center gap-1.5 mt-2">
                        <button
                          type="button"
                          onClick={() => setSelectedSourceId(source.id)}
                          className="h-8 w-8 rounded-lg border inline-flex items-center justify-center"
                          style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-secondary)' }}
                          title="View details"
                        >
                          <Eye className="h-3.5 w-3.5" />
                        </button>
                        <button
                          type="button"
                          onClick={() => void runTest(source)}
                          disabled={testingId === source.id}
                          className="h-8 w-8 rounded-lg border inline-flex items-center justify-center disabled:opacity-50"
                          style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-secondary)' }}
                          title="Test connection"
                        >
                          <RefreshCw className={`h-3.5 w-3.5 ${testingId === source.id ? 'animate-spin' : ''}`} />
                        </button>
                        <button
                          type="button"
                          onClick={() => openEditModal(source)}
                          className="h-8 w-8 rounded-lg border inline-flex items-center justify-center"
                          style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-secondary)' }}
                          title="Edit data source"
                        >
                          <Pencil className="h-3.5 w-3.5" />
                        </button>
                        <button
                          type="button"
                          onClick={() => setDeleteTarget(source)}
                          className="h-8 w-8 rounded-lg border inline-flex items-center justify-center"
                          style={{ borderColor: 'var(--pc-border)', color: 'var(--color-status-error)' }}
                          title="Delete data source"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {selectedSource && (
        <DataSourceDetails
          source={selectedSource}
          connector={connectors.find((item) => item.id === selectedSource.connector_id) ?? null}
          onEdit={() => openEditModal(selectedSource)}
          onTest={() => void runTest(selectedSource)}
          testing={testingId === selectedSource.id}
        />
      )}

      <div className="grid gap-4 lg:grid-cols-3">
        <InfoPanel
          icon={LockKeyhole}
          title="Connection model"
          items={['Read-only credentials', 'Encrypted manual secrets', 'Network policy binding']}
        />
        <InfoPanel
          icon={Boxes}
          title="Big data coverage"
          items={['Hive metastore', 'Iceberg catalogs', 'Kafka topics and schema registry']}
        />
        <InfoPanel
          icon={ShieldCheck}
          title="Governance hooks"
          items={['Connection tests', 'Source discovery audit', 'Bounded preview records']}
        />
      </div>

      {modalOpen && selectedConnector && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <button
            type="button"
            aria-label="Close data source form"
            className="absolute inset-0 bg-black/60"
            onClick={closeModal}
          />
          <div
            className="relative w-full max-w-5xl max-h-[92vh] overflow-hidden rounded-xl border shadow-2xl flex flex-col"
            style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}
          >
            <div className="flex items-center justify-between gap-4 px-5 py-4 border-b shrink-0" style={{ borderColor: 'var(--pc-border)' }}>
              <div>
                <h2 className="text-base font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
                  {editingSource ? 'Edit data source' : 'New data source'}
                </h2>
                <p className="text-xs mt-1" style={{ color: 'var(--pc-text-muted)' }}>
                  {editingSource
                    ? 'Update ownership, policy, and connector parameters. Leave masked secrets unchanged to keep the current value.'
                    : 'Choose a connector first. Required parameters change by source system.'}
                </p>
              </div>
              <button
                type="button"
                onClick={closeModal}
                className="h-9 w-9 rounded-xl border inline-flex items-center justify-center"
                style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-muted)' }}
                aria-label="Close"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="p-5 space-y-5 overflow-y-auto">
              {formError && (
                <div className="rounded-xl border px-3 py-2 text-sm" style={{ borderColor: 'var(--pc-danger)', color: 'var(--pc-danger)' }}>
                  {formError}
                </div>
              )}

              <label className="block">
                <span className="text-xs font-medium" style={{ color: 'var(--pc-text-muted)' }}>
                  Connector
                </span>
                <select
                  value={form.connectorId}
                  onChange={(event) => selectConnector(event.target.value)}
                  className="input-electric w-full px-3 py-2.5 text-sm mt-1"
                >
                  {categoryOrder.map((category) => (
                    <optgroup key={category} label={categoryLabels[category]}>
                      {connectors
                        .filter((connector) => connector.category === category)
                        .map((connector) => (
                          <option key={connector.id} value={connector.id}>
                            {connector.label}
                          </option>
                        ))}
                    </optgroup>
                  ))}
                </select>
                <ConnectorSummary connector={selectedConnector} />
              </label>

              <div className="grid gap-4 md:grid-cols-2">
                <TextField
                  label="Name"
                  value={form.name}
                  placeholder={`e.g. ${selectedConnector.label} finance source`}
                  onChange={(value) => setForm((current) => ({ ...current, name: value }))}
                />
                <TextField
                  label="Environment"
                  value={form.environment}
                  placeholder="e.g. Production"
                  onChange={(value) => setForm((current) => ({ ...current, environment: value }))}
                />
                <TextField
                  label="Owner"
                  value={form.owner}
                  placeholder="e.g. Finance data team"
                  onChange={(value) => setForm((current) => ({ ...current, owner: value }))}
                />
                <TextField
                  label="Access policy"
                  value={form.policy}
                  placeholder="Read-only"
                  onChange={(value) => setForm((current) => ({ ...current, policy: value }))}
                />
              </div>

              <div>
                <div className="flex items-center gap-2 mb-3">
                  {renderConnectorIcon(selectedConnector)}
                  <h3 className="text-sm font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
                    {selectedConnector.label} parameters
                  </h3>
                </div>
                <div className="grid gap-4 md:grid-cols-2">
                  {selectedConnector.fields.map((field) => (
                    <ConnectorFieldInput
                      key={`${selectedConnector.id}-${field.key}`}
                      field={field}
                      value={form.params[field.key] ?? ''}
                      onChange={(value) => updateParam(field.key, value)}
                    />
                  ))}
                </div>
              </div>

              <label className="block">
                <span className="text-xs font-medium" style={{ color: 'var(--pc-text-muted)' }}>
                  Description
                </span>
                <textarea
                  value={form.description}
                  onChange={(event) => setForm((current) => ({ ...current, description: event.target.value }))}
                  placeholder="Business purpose, data domain, or access notes"
                  className="input-electric w-full px-3 py-2.5 text-sm mt-1 min-h-24 resize-y"
                />
              </label>
            </div>

            <div className="flex items-center justify-end gap-3 px-5 py-4 border-t shrink-0" style={{ borderColor: 'var(--pc-border)' }}>
              <button
                type="button"
                onClick={closeModal}
                className="px-4 py-2 rounded-xl border text-sm"
                style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-muted)' }}
              >
                Cancel
              </button>
              <button
                type="button"
                onClick={() => void saveDataSource()}
                disabled={submitting}
                className="btn-electric inline-flex items-center justify-center gap-2 px-4 py-2 rounded-xl text-sm disabled:opacity-50"
              >
                {submitting ? <RefreshCw className="h-4 w-4 animate-spin" /> : <Plus className="h-4 w-4" />}
                {editingSource ? 'Save changes' : 'Create source'}
              </button>
            </div>
          </div>
        </div>
      )}

      {deleteTarget && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <button
            type="button"
            aria-label="Close delete confirmation"
            className="absolute inset-0 bg-black/60"
            onClick={() => setDeleteTarget(null)}
          />
          <div
            className="relative w-full max-w-md rounded-xl border shadow-2xl p-5"
            style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}
          >
            <div className="flex items-start gap-3">
              <div className="h-10 w-10 rounded-xl border inline-flex items-center justify-center shrink-0" style={{ borderColor: 'var(--color-status-error)', color: 'var(--color-status-error)' }}>
                <Trash2 className="h-4 w-4" />
              </div>
              <div className="min-w-0">
                <h2 className="text-base font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
                  Delete data source
                </h2>
                <p className="text-sm mt-2" style={{ color: 'var(--pc-text-muted)' }}>
                  Delete {deleteTarget.name}? Agents and dataset jobs will no longer be able to use this source registration.
                </p>
              </div>
            </div>
            <div className="flex items-center justify-end gap-3 mt-6">
              <button
                type="button"
                onClick={() => setDeleteTarget(null)}
                className="px-4 py-2 rounded-xl border text-sm"
                style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-muted)' }}
              >
                Cancel
              </button>
              <button
                type="button"
                onClick={() => void deleteSource()}
                disabled={deletingId === deleteTarget.id}
                className="px-4 py-2 rounded-xl border text-sm inline-flex items-center gap-2 disabled:opacity-50"
                style={{ borderColor: 'var(--color-status-error)', color: 'var(--color-status-error)' }}
              >
                {deletingId === deleteTarget.id ? <RefreshCw className="h-4 w-4 animate-spin" /> : <Trash2 className="h-4 w-4" />}
                Delete
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function trimParams(params: Record<string, string>): Record<string, string> {
  return Object.fromEntries(Object.entries(params).map(([key, value]) => [key, value.trim()]));
}

function defaultParamsForConnector(connector: EnterpriseConnector): Record<string, string> {
  return Object.fromEntries(
    connector.fields
      .filter((field) => field.key === 'port' && field.placeholder)
      .map((field) => [field.key, field.placeholder ?? '']),
  );
}

function testColor(status: string): string {
  if (status === 'healthy') return 'var(--color-status-success)';
  if (status === 'failed') return 'var(--color-status-error)';
  return 'var(--pc-text-muted)';
}

function renderConnectorIcon(connector: EnterpriseConnector) {
  const Icon = categoryIcons[connector.category] ?? Database;
  return <Icon className="h-4 w-4" style={{ color: 'var(--pc-accent)' }} />;
}

function formatDate(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return 'Unknown';
  return date.toLocaleString(undefined, {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

function connectionSummary(source: EnterpriseDataSource, connector?: EnterpriseConnector | null): string {
  if (source.connector_id === 'postgresql' || source.connector_id === 'mysql' || source.connector_id === 'sqlserver') {
    return `${source.params.host ?? 'host'}:${source.params.port ?? 'port'} / ${source.params.database ?? 'database'}`;
  }
  if (source.connector_id === 'oracle') {
    return `${source.params.host ?? 'host'}:${source.params.port ?? '1521'} / ${source.params.serviceName ?? 'service'}`;
  }
  if (source.connector_id === 'kafka') return source.params.bootstrapServers ?? 'Bootstrap servers';
  if (source.connector_id === 'hive') return source.params.metastoreUri ?? 'Metastore URI';
  if (source.connector_id === 'iceberg') return source.params.catalogUri ?? 'Catalog URI';
  if (source.connector_id === 's3') return `${source.params.bucket ?? 'bucket'} / ${source.params.region ?? 'region'}`;
  if (source.connector_id === 'gcs') return source.params.bucket ?? 'bucket';
  if (source.connector_id === 'sftp') return `${source.params.host ?? 'host'}:${source.params.port ?? '22'}`;
  if (source.connector_id === 'salesforce') return source.params.instanceUrl ?? 'Instance URL';
  return connector?.summary ?? source.connector_id;
}

function DataSourceDetails({
  source,
  connector,
  onEdit,
  onTest,
  testing,
}: {
  source: EnterpriseDataSource;
  connector: EnterpriseConnector | null;
  onEdit: () => void;
  onTest: () => void;
  testing: boolean;
}) {
  const fields = connector?.fields ?? [];
  return (
    <section className="rounded-xl border p-5" style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}>
      <div className="flex flex-col gap-4 lg:flex-row lg:items-start lg:justify-between">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            {connector ? renderConnectorIcon(connector) : <Database className="h-4 w-4" style={{ color: 'var(--pc-accent)' }} />}
            <h2 className="text-base font-semibold truncate" style={{ color: 'var(--pc-text-primary)' }}>
              {source.name}
            </h2>
          </div>
          <p className="text-sm mt-2 max-w-3xl" style={{ color: 'var(--pc-text-muted)' }}>
            {source.description || connector?.summary || 'No description provided.'}
          </p>
        </div>
        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={onTest}
            disabled={testing}
            className="px-3 py-2 rounded-xl border text-sm inline-flex items-center gap-2 disabled:opacity-50"
            style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-secondary)' }}
          >
            <RefreshCw className={`h-4 w-4 ${testing ? 'animate-spin' : ''}`} />
            Test
          </button>
          <button
            type="button"
            onClick={onEdit}
            className="px-3 py-2 rounded-xl border text-sm inline-flex items-center gap-2"
            style={{ borderColor: 'var(--pc-border)', color: 'var(--pc-text-secondary)' }}
          >
            <Pencil className="h-4 w-4" />
            Edit
          </button>
        </div>
      </div>

      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4 mt-5">
        <DetailItem label="Connector" value={connector?.label ?? source.connector_id} />
        <DetailItem label="Environment" value={source.environment} />
        <DetailItem label="Owner" value={source.owner || 'Unassigned'} />
        <DetailItem label="Policy" value={source.policy} />
        <DetailItem label="Created" value={formatDate(source.created_at)} />
        <DetailItem label="Updated" value={formatDate(source.updated_at)} />
        <DetailItem label="Status" value={source.last_test_status ?? source.status} tone={testColor(source.last_test_status ?? source.status)} />
        <DetailItem label="Connection" value={connectionSummary(source, connector)} />
      </div>

      <div className="mt-5">
        <h3 className="text-sm font-semibold mb-3" style={{ color: 'var(--pc-text-primary)' }}>
          Parameters
        </h3>
        <div className="grid gap-2 md:grid-cols-2 xl:grid-cols-3">
          {fields.map((field) => (
            <div
              key={field.key}
              className="rounded-lg border px-3 py-2 min-w-0"
              style={{ borderColor: 'var(--pc-border)', background: 'rgba(255, 255, 255, 0.02)' }}
            >
              <div className="text-xs" style={{ color: 'var(--pc-text-muted)' }}>
                {field.label}
              </div>
              <div className="text-sm truncate mt-1" style={{ color: 'var(--pc-text-primary)' }}>
                {field.secret_ref ? (source.params[field.key] ? 'Set' : 'Not set') : source.params[field.key] || 'Not set'}
              </div>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

function DetailItem({ label, value, tone }: { label: string; value: string; tone?: string }) {
  return (
    <div className="min-w-0">
      <div className="text-xs" style={{ color: 'var(--pc-text-muted)' }}>
        {label}
      </div>
      <div className="text-sm truncate mt-1" style={{ color: tone ?? 'var(--pc-text-primary)' }}>
        {value}
      </div>
    </div>
  );
}

function ConnectorSummary({ connector }: { connector: EnterpriseConnector }) {
  const Icon = categoryIcons[connector.category] ?? Database;
  return (
    <div
      className="mt-3 rounded-xl border p-3 flex items-start gap-3"
      style={{ borderColor: 'var(--pc-border)', background: 'rgba(255, 255, 255, 0.02)' }}
    >
      <Icon className="h-4 w-4 mt-0.5 shrink-0" style={{ color: 'var(--pc-accent)' }} />
      <div className="min-w-0">
        <div className="text-sm font-medium" style={{ color: 'var(--pc-text-primary)' }}>
          {connector.label}
        </div>
        <p className="text-xs mt-1" style={{ color: 'var(--pc-text-muted)' }}>
          {connector.summary}
        </p>
      </div>
    </div>
  );
}

function InfoPanel({
  icon: Icon,
  title,
  items,
}: {
  icon: LucideIcon;
  title: string;
  items: string[];
}) {
  return (
    <div className="rounded-xl border p-5" style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}>
      <div className="flex items-center gap-2 mb-4">
        <Icon className="h-4 w-4" style={{ color: 'var(--pc-accent)' }} />
        <h2 className="text-sm font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
          {title}
        </h2>
      </div>
      <ul className="space-y-3">
        {items.map((item) => (
          <li key={item} className="flex items-start gap-2 text-sm" style={{ color: 'var(--pc-text-muted)' }}>
            <CheckCircle2 className="h-4 w-4 mt-0.5 shrink-0" style={{ color: 'var(--pc-text-faint)' }} />
            <span>{item}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function ConnectorFieldInput({
  field,
  value,
  onChange,
}: {
  field: EnterpriseConnectorField;
  value: string;
  onChange: (value: string) => void;
}) {
  if (field.type === 'select') {
    return (
      <label className="block">
        <span className="text-xs font-medium" style={{ color: 'var(--pc-text-muted)' }}>
          {field.label}
          {field.required ? ' *' : ''}
        </span>
        <select
          value={value}
          onChange={(event) => onChange(event.target.value)}
          className="input-electric w-full px-3 py-2.5 text-sm mt-1"
        >
          <option value="">Select...</option>
          {field.options.map((option) => (
            <option key={option} value={option}>
              {option}
            </option>
          ))}
        </select>
      </label>
    );
  }

  return (
    <TextField
      label={`${field.label}${field.required ? ' *' : ''}`}
      value={value}
      placeholder={field.placeholder ?? ''}
      type={field.type === 'number' ? 'number' : field.type === 'password' ? 'password' : 'text'}
      onChange={onChange}
    />
  );
}

function TextField({
  label,
  value,
  placeholder,
  type = 'text',
  onChange,
}: {
  label: string;
  value: string;
  placeholder: string;
  type?: 'text' | 'number' | 'password';
  onChange: (value: string) => void;
}) {
  return (
    <label className="block">
      <span className="text-xs font-medium" style={{ color: 'var(--pc-text-muted)' }}>
        {label}
      </span>
      <input
        type={type}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={placeholder}
        className="input-electric w-full px-3 py-2.5 text-sm mt-1"
      />
    </label>
  );
}
