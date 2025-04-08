class AIActionBase {
public:
	// virtual bool Init(const AICreationData& CreationData) = 0;

	// Called when the action starts/stops execution
	virtual void Select() {}
	virtual void Deselect() {}

	// Called every frame while the action is selected
	virtual void Update() {}

	// Check whether this action is finished executing
	virtual bool IsDone() { return true; }
};