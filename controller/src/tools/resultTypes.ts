export type Res<T, E = unknown> = {
    success: true,
    val: T,
} | {
    success: false,
    err: E,
}

type TauriTypedError<T, E> = { status: "ok"; data: T } | { status: "error"; error: E };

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

// export function unwrap<T, E>(val: Res<T, E> | TauriTypedError<T, E>): T {
//     if("status" in val) {
//         if(val.status == "ok") {
//             return val.data;
//         } else {
//             throw new Error(val.error);
//         }
//     }
//     if("success" in val && val.success) {
//         return val.val;
//     }
// }
export class R<T, E> {
    success: boolean;
    val?: T;
    err?: E;
    constructor(val: Res<T, E> | TauriTypedError<T, E>) {
        if ("status" in val) {
            if (val.status == "ok") {
                this.success = true;
                this.val = val.data;
            } else {
                this.success = false;
                this.err = val.error;
            }
        } else {
            this.success = val.success;
            if (val.success) {
                this.val = val.val;
            } else {
                this.err = val.err;
            }
        }
    }

    unwrap(): T {
        if (this.success) {
            return this.val!;
        }
        throw new Error("unwrap was called", { cause: this.err });
    }

    unwrap_or(or: T): T {
        if (this.success) {
            return this.val!;
        }
        return or;
    }

    unwrap_or_else(or: () => T): T {
        if (this.success) {
            return this.val!;
        }
        return or();
    }

    map<U>(mapper: (val: T) => U): R<U, E> {
        if (this.success) {
            this.val = mapper(this.val!) as any;
        }
        return this as any;
    }

    match<O>(ok: (val: T) => O, err: (val: E) => O): O {
        if (this.success) {
            return ok(this.val!);
        } else {
            return err(this.err!);
        }
    }
}


