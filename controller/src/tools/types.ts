export type Res<T, E = unknown> = {
    success: true,
    val: T,
} | {
    success: false,
    err: E,
}

export function ok<E>(): Res<undefined, E>;
export function ok<T, E>(val: T): Res<T, E>;
export function ok<T, E>(val?: any): any {
    return {
        success: true,
        val
    }
}

export function err<T, E>(err: E): Res<T, E> {
    return {
        success: false,
        err
    }
}
