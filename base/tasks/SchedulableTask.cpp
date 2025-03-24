#include <memory>
#include <vector>

class SchedulableTask {
public:
	SchedulableTask(
		const string& name,
		ExecutionContext* execution_context
	);

	virtual ~SchedulableTask() = default;

	virtual std::vector<SchedulableTask*> GetChildren() = 0;
	virtual bool AddChild(std::unique_ptr<SchedulableTask> child) = 0;

	virtual TaskStatus Step();
	virtual bool IsFailure() const;
	virtual bool IsTerminated() const;
	virtual TaskStatus GetStatus() const;

protected:
	virtual TaskStatus PerformAction() = 0;
	virtual void SetStatus(TaskStatus status);

	TaskStatus SchedulableTask::Step() {
		if (!IsTerminated()) {
			SetStatus(PerformAction());
		}

		return GetStatus();
	}

private:
	string name_;
	ExecutionContext* execution_context_;
	TaskStatus status_;
};

class ContainerTask : public SchedulableTask {
public:
	ContainerTask(
		const string& name,
		ExecutionContext* execution_context
	);

	~ContainerTask() override = default;
	std::vector<SchedulableTask*> GetChildren() override;

	bool AddChild(
		std::unique_ptr<SchedulableTask> child
	) override;

private:
	std::vector<std::unique_ptr<SchedulableTask>> children_;
};

class SequenceTask : public ContainerTask {
public:
	SequenceTask(
		string name,
		ExecutionContext* execution_context
	);
	~SequenceTask() override = default;

protected:
	uint current_task_;
	TaskStatus PerformAction() override;
	virtual bool AdvanceToNextChild();
	virtual TaskStatus HandleChildFailure(TaskStatus child_status);
};

TaskStatus SequenceTask::PerformAction() {
	if (GetStatus() == WAITING) {
		SetStatus(STEPPING);
		current_task_ = 0;
	}

	TaskStatus child_status{STEPPING};
	auto child = GetCurrentChild();

	if (child != nullptr) {
		// Step the child unless it has stopped.
		if (!child->IsTerminated()) {
			child->Step();
		}
		// Now check for and handle completed children.
		if (child->IsTerminated()) {
			if (child->IsFailure()) {
				// Propagate child failure up
				child_status = child->GetStatus();
			} else {
				// Move to next task
				AdvanceToNextChild();
			}
		}
	}
	// Now check for and handle failed children.
	if (IsStatusFailure(child_status)) {
	SetStatus(HandleChildFailure(child_status));
	} else if (current_task_ >= GetChildren().size()) {
	SetStatus(SUCCESS);
	}
	// Propagate status up the API.
	return GetStatus();
}

bool SequenceTask::AdvanceToNextChild() {
	// Advance until we run out of children.
	current_task_++;
	return HasCurrentChild();
}

TaskStatus SequenceTask::HandleChildFailure(TaskStatus child_status) {
	// Propagate failure up to parent.
	return child_status;
}