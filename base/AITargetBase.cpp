class AITargetBase {
public:
	virtual bool Init(const AICreationData& cd) = 0;

	// Get the target's position.
	// If the target has an entity, it should generally be that entity's position.
	virtual const AIVectorBase* GetPosition() const = 0;

	// Not all types of targets have entities. If this one does, get it.
	virtual AIEntityInfo* GetEntity() const { return NULL; }
	virtual bool HasEntity() const { return false; }

	// Checks whether the target is valid. For instance, a
	// target that tracks a particular contact by name might
	// become invalid if we don't have contact with that
	// name. Most target types are always valid.
	virtual bool IsValid() const { return true; }
};