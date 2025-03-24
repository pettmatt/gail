class AIConsiderationBase {
public:
	// Load configuration
	virtual bool Init(const AICreationData& cd) = 0;
	virtual void Calculate() = 0;

	// GAIA weigths. Results are computed with Calculate()
	virtual float GetAddend() const;
	virtual float GetMultiplier() const;
	virtual float GetRank() const;

	// Some considerations need to know when they are selected or deselected
	virtual void Select() {}
	virtual void Deselect() {}
};