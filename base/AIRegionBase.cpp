class AIRegionBase {
public:
	virtual bool Init(const AICreationData& cd) = 0;
	virtual bool IsInRegion(const AIVector& pos) const = 0;

	// Set the outVal parameter to a random position within the region.
	// Might fail on specific shapes.
	virtual bool GetRandomPosition(AIVector& outVal) const = 0;
};