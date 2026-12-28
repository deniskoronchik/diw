import type { Plan } from './plan';

interface Props {
  plan: Plan;
  appearance: Plan['appearance'];
  banner?: string;
  mascot?: string;
}

export function DashboardHero({ plan, appearance, banner, mascot }: Props) {
  const { done, total } = plan.summary;
  const percent = total ? Math.round((1000 * done) / total) / 10 : 0;
  return (
    <div className={mascot ? 'hero with-mascot' : 'hero'}>
      {banner && <img className="banner" src={banner} alt="" />}
      {mascot && <img className="mascot" src={mascot} alt="" />}
      {appearance.subtitle && <p className="subtitle">{appearance.subtitle}</p>}
      <h1>{appearance.title}</h1>
      <div className="line">
        <span>
          {done} of {total} {plan.directory ? 'tasks' : 'release tasks'} complete
        </span>
        <b>{percent}%</b>
      </div>
      <progress max={total || 1} value={done} aria-label={plan.directory ? 'Project progress' : 'Release progress'} />
    </div>
  );
}
