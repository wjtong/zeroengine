import { EnterpriseDataShell, enterpriseIcons } from './EnterpriseDataShell';

export default function Datasets() {
  return (
    <EnterpriseDataShell
      title="Datasets"
      eyebrow="Governed data plane"
      description="Enterprise datasets are the only data assets business agents can query."
      icon={enterpriseIcons.folderKanban}
      metrics={[
        { label: 'Datasets', value: '0' },
        { label: 'Published versions', value: '0' },
        { label: 'Document indexes', value: '0' },
        { label: 'Dataset queries today', value: '0' },
      ]}
      emptyTitle="No governed datasets yet"
      emptyDescription="Datasets will appear here after chat-driven data changes create published dataset versions."
      emptyAction={{ label: 'Open agent chat', to: '/agents' }}
      sections={[
        {
          title: 'Structured datasets',
          icon: enterpriseIcons.database,
          items: ['PostgreSQL-backed tables', 'Schema fingerprints', 'Versioned query boundary'],
        },
        {
          title: 'Document indexes',
          icon: enterpriseIcons.fileSearch,
          items: ['Original files stay in source systems', 'Index rows carry source references', 'Source ACLs gate search results'],
        },
        {
          title: 'Agent access',
          icon: enterpriseIcons.messageSquare,
          items: ['Dataset tools only', 'No direct source reads', 'Audited result metadata'],
        },
      ]}
    />
  );
}
