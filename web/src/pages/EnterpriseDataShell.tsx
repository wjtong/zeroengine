import type { LucideIcon } from 'lucide-react';
import {
  Activity,
  CheckCircle2,
  Database,
  FileSearch,
  FolderKanban,
  GitBranch,
  History,
  LockKeyhole,
  MessageSquare,
  Plus,
  Search,
  ShieldCheck,
} from 'lucide-react';
import { Link } from 'react-router-dom';

interface Metric {
  label: string;
  value: string;
}

interface EmptyAction {
  label: string;
  to: string;
}

interface EnterpriseDataShellProps {
  title: string;
  eyebrow: string;
  description: string;
  icon: LucideIcon;
  metrics: Metric[];
  sections: Array<{
    title: string;
    icon: LucideIcon;
    items: string[];
  }>;
  emptyTitle: string;
  emptyDescription: string;
  emptyAction?: EmptyAction;
}

export function EnterpriseDataShell({
  title,
  eyebrow,
  description,
  icon: Icon,
  metrics,
  sections,
  emptyTitle,
  emptyDescription,
  emptyAction,
}: EnterpriseDataShellProps) {
  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6 animate-fade-in">
      <header className="flex flex-col gap-4 lg:flex-row lg:items-start lg:justify-between">
        <div className="flex items-start gap-4 min-w-0">
          <div
            className="h-12 w-12 rounded-2xl flex items-center justify-center shrink-0"
            style={{ background: 'var(--pc-accent-glow)' }}
          >
            <Icon className="h-6 w-6" style={{ color: 'var(--pc-accent)' }} />
          </div>
          <div className="min-w-0">
            <p
              className="text-[11px] font-semibold uppercase tracking-wider mb-1"
              style={{ color: 'var(--pc-text-muted)' }}
            >
              {eyebrow}
            </p>
            <h1 className="text-2xl font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
              {title}
            </h1>
            <p className="text-sm mt-2 max-w-3xl" style={{ color: 'var(--pc-text-muted)' }}>
              {description}
            </p>
          </div>
        </div>
        {emptyAction && (
          <Link
            to={emptyAction.to}
            className="btn-electric inline-flex items-center justify-center gap-2 px-4 py-2 rounded-xl text-sm shrink-0"
          >
            <Plus className="h-4 w-4" />
            {emptyAction.label}
          </Link>
        )}
      </header>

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

      <div
        className="rounded-2xl border-2 border-dashed px-6 py-10 text-center"
        style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}
      >
        <div
          className="h-12 w-12 rounded-2xl mx-auto mb-4 flex items-center justify-center"
          style={{ background: 'var(--pc-accent-glow)' }}
        >
          <Search className="h-6 w-6" style={{ color: 'var(--pc-accent)' }} />
        </div>
        <h2 className="text-base font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
          {emptyTitle}
        </h2>
        <p className="text-sm mt-2 max-w-2xl mx-auto" style={{ color: 'var(--pc-text-muted)' }}>
          {emptyDescription}
        </p>
      </div>

      <div className="grid gap-4 lg:grid-cols-3">
        {sections.map((section) => (
          <div
            key={section.title}
            className="rounded-2xl border p-5"
            style={{ borderColor: 'var(--pc-border)', background: 'var(--pc-bg-surface)' }}
          >
            <div className="flex items-center gap-2 mb-4">
              <section.icon className="h-4 w-4" style={{ color: 'var(--pc-accent)' }} />
              <h2 className="text-sm font-semibold" style={{ color: 'var(--pc-text-primary)' }}>
                {section.title}
              </h2>
            </div>
            <ul className="space-y-3">
              {section.items.map((item) => (
                <li key={item} className="flex items-start gap-2 text-sm" style={{ color: 'var(--pc-text-muted)' }}>
                  <CheckCircle2 className="h-4 w-4 mt-0.5 shrink-0" style={{ color: 'var(--pc-text-faint)' }} />
                  <span>{item}</span>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
    </div>
  );
}

export const enterpriseIcons = {
  activity: Activity,
  database: Database,
  fileSearch: FileSearch,
  folderKanban: FolderKanban,
  gitBranch: GitBranch,
  history: History,
  lockKeyhole: LockKeyhole,
  messageSquare: MessageSquare,
  shieldCheck: ShieldCheck,
};
