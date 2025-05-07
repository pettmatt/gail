struct TranspositionTable;

impl TranspositionTable {
	fn has(worldModel);
	fn add(worldModel, depth);
}

fn planAction(worldModel, goal, heuristic, maxDepth) {
	// Initial cutoff is the heuristic from the start model
	let cutoff = heuristic.estimate(worldModel);
	// Create a transposition table
	let transpositionTable = TranspositionTable.new();

	// Iterate the depth first search until we have a valid
	// plan, or until we know there is none possible
	while cutoff >= 0 {
		// Get the new cutoff, or best action from the search
		let (cutoff, action) = doDepthFirst(worldModel, goal, transpositionTable, heuristic, maxDepth, cutoff);
		// If we have an action, return it
		if bestAction {
			action
		}
	}
}

fn doDepthFirst(worldModel, goal, heuristic, transpositionTable, maxDepth, cutoff) {
	// Create storage for world models at each depth, and
	// actions that correspond to them, with their cost
	models = WorldModel.new[maxDepth+1];
	actions = Action.new[maxDepth];
	costs = float.new[maxDepth];
	// Set up the initial data
	models[0] = worldModel;
	currentDepth = 0;
	// Keep track of the smallest pruned cutoff
	smallestCutoff = infinity;
	// Iterate until we have completed all actions at depth zero.
	while currentDepth >= 0 {
		// Check if we have a goal
		if goal.isFulfilled(models[currentDepth]) {
			// We can return from the depth first search
			// immediately with the result
			return (cutoff, actions[0])
		}
	}
	
	// Check if we’re at maximum depth
	if currentDepth >= maxDepth {
		// We’re done at this depth, so drop back
		currentDepth -= 1;
		// Jump to the next iteration
		continue;
	}

	// Calculate the total cost of the plan, we’ll need it in all other cases
	cost = heuristic.estimate(models[currentDepth]) + costs[currentDepth];
	// Check if we need to prune based on the cost
	if cost > cutoff {
		// Check if this is the lowest prune
		if cutoff < smallestCutoff {
			smallestCutoff = cutoff;
			// We’re done at this depth, so drop back
			currentDepth -= 1;
			// Jump to the next iteration
			continue;
		}
	}

	// Otherwise, we need to try the next action
	nextAction = models[currentDepth].nextAction();
	if nextAction {
		// We have an action to apply, copy the current model
		models[currentDepth+1] = models[currentDepth];
		// and apply the action to the copy
		actions[currentDepth] = nextAction;
		models[currentDepth+1].applyAction(nextAction);
		costs[currentDepth+1] = costs[currentDepth] +
		nextAction.getCost();
	}
	// Check if we’ve already seen this state
	if !transitionTable.has(models[currentDepth+1]) {
		// Process the new state on the next iteration
		currentDepth += 1;
		// Otherwise, we don’t bother processing it, since
		// we have seen it before.
		// Set the new model in the transition table
		transitionTable.add(models[currentDepth+1], currentDepth);
		// Otherwise we have no action to try, so we’re
		// done at this level
	} else {
		// Drop back to the next highest level
		currentDepth -= 1;
		// We’ve finished iterating, and didn’t find an action,
		// return the smallest cutoff
		return (smallestCutoff, None)
	}
}

struct TranspositionTable {
	// Holds a single table entry
	entry: None
}

	// Holds the world model for the entry, all entries are initially empty
	// worldModel = None
	// Holds the depth that the world model was found at.
	// This is initially infinity, because the replacement
	// strategy we use in the add method can then treat
	// entries the same way whether they are empty or not.
	// depth = infinity
	// A fixed size array of entries
	// entries
	// The number of entries in the array
	// size

impl TranspositionTable {
	fn has(worldModel) {
		// Get the hash value
		hashValue = hash(worldModel);
		// Find the entry
		entry = entries[hashValue % size];
		// Check if is the right one
		entry.worldModel == worldModel
	}

	fn add(worldModel, depth) {
		// Get the hash value
		hashValue = hash(worldModel);
		// Find the entry
		entry = entries[hashValue % size];

		// Check if it is the right world model
		if entry.worldModel == worldModel {
			// If we have a lower depth, use the new one
			if depth < entry.depth: entry.depth = depth
		}

		// Otherwise we have a clash (or an empty slot)
		else {
			// Replace the slot if our new depth is lower
			if depth < entry.depth {
				entry.worldModel = worldModel;
				entry.depth = depth;
			}
		}
	}
}