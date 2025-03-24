class AIReasonerBase {
public:
	virtual bool Init(const AICreationData& cd);

	// Utilized by picker to add or remove options
	void AddOption(AIOptionBase& option);
	void Clear();

	// Enable or disable the reasoner
	void Enable();
	void Disable();
	bool IsEnabled() const;

	// Don't overload Update(), instead try overloading Think()
	void Update();

	// Returns the current selected option, if any
	AIOptionBase* GetSelectedOption();

	// Often considered to be done if there is not selected option
	// (can fail to pick or doesn't have options to pick from)
	virtual bool IsDone();

protected:
	void Sense();
	virtual void Think();
	void Act();
};