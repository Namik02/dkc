import type { WorkflowStage } from "@/types";

export function WorkflowStepper({ stages }: { stages: WorkflowStage[] }) {
  return (
    <div className="stepper">
      {stages.map((stage, i) => (
        <div key={stage.id} className={`stepper-item${stage.state !== "available" ? ` ${stage.state}` : ""}`}>
          <div className="stepper-index">{i + 1}</div>
          <div>
            <div className="stepper-title">{stage.title}</div>
            <div className="stepper-desc">{stage.description}</div>
          </div>
        </div>
      ))}
    </div>
  );
}
