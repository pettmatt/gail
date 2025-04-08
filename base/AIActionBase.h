#ifndef AI_ACTION_BASE_H
#define AI_ACTION_BASE_H

#include "core/object/ref_counted.h"

class AIActionBase : public RefCounted {
	GDCLASS(AIActionBase, RefCounted);

public:
	// bool Init(const AICreationData& CreationData);
	void Select();
    void Deselect();
    void Update();
    bool IsDone();

protected:
	static void _bind_methods();
};

#endif