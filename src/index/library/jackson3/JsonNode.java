package tools.jackson.databind;

import tools.jackson.databind.node.JsonNodeType;

public abstract class JsonNode implements Iterable<JsonNode> {

    public abstract boolean isEmbeddedValue();

    public abstract boolean isEmpty();

    public abstract boolean isValueNode();

    public abstract boolean isContainer();

    public abstract boolean isMissingNode();

    public abstract boolean isArray();

    public abstract boolean isObject();

    public abstract JsonNodeType getNodeType();

    public abstract boolean isPojo();

    public abstract boolean isNumber();

    public abstract boolean isIntegralNumber();

    public abstract boolean isFloatingPointNumber();

    public abstract boolean isShort();

    public abstract boolean isInt();

    public abstract boolean isLong();

    public abstract boolean isFloat();

    public abstract boolean isDouble();

    public abstract boolean isBigDecimal();

    public abstract boolean isBigInteger();

    public abstract boolean isString();

    @Deprecated
    public abstract boolean isTextual();

    public abstract boolean isBoolean();

    public abstract boolean isNull();

    public abstract boolean isBinary();
}
