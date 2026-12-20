package uy.kohesive.injekt.api;

import java.lang.reflect.ParameterizedType;
import java.lang.reflect.Type;

/** Mimics injekt's FullTypeReference: subclasses carry the requested type as a generic argument. */
public abstract class FullTypeReference<T> {
    public FullTypeReference() {
    }

    public Type getType() {
        Type superclass = getClass().getGenericSuperclass();
        if (superclass instanceof ParameterizedType) {
            Type[] args = ((ParameterizedType) superclass).getActualTypeArguments();
            if (args.length > 0) {
                return args[0];
            }
        }
        return Object.class;
    }
}
