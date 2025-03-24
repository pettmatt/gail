class AIWeighFunctionBase {
public:
	virtual bool Init(const AICreationData& cd) = 0;

	virtual const AIWeightValues& CalcBool(bool b);
	virtual const AIWeightValues& CalcInt(int i);
	virtual const AIWeightValues& CalcFloat(float f);
	virtual const AIWeightValues& CalcString(AIString s);

	virtual void Select() {}
	virtual void Deselect() {}
}