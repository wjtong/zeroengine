import { EnterpriseDataShell, enterpriseIcons } from './EnterpriseDataShell';

export default function Governance() {
  return (
    <EnterpriseDataShell
      title="Governance"
      eyebrow="Chat-native audit"
      description="Data work is tracked as conversation-linked events, activities, change sets, versions, lineage, quality results, and policy decisions."
      icon={enterpriseIcons.shieldCheck}
      metrics={[
        { label: 'Agent events', value: '0' },
        { label: 'Data activities', value: '0' },
        { label: 'Change sets', value: '0' },
        { label: 'Lineage edges', value: '0' },
      ]}
      emptyTitle="No governance events recorded"
      emptyDescription="Governance timelines will populate after enterprise data tools start recording source inspections, approvals, data changes, lineage, and quality checks."
      emptyAction={{ label: 'View design', to: '/datasets' }}
      sections={[
        {
          title: 'Chat context',
          icon: enterpriseIcons.messageSquare,
          items: ['Conversation reference', 'Message reference', 'Agent event trace'],
        },
        {
          title: 'Data changes',
          icon: enterpriseIcons.history,
          items: ['DataChangeSet boundary', 'DatasetVersion result', 'Approval activity link'],
        },
        {
          title: 'Evidence',
          icon: enterpriseIcons.gitBranch,
          items: ['Lineage edges', 'Quality results', 'Policy decisions'],
        },
      ]}
    />
  );
}
