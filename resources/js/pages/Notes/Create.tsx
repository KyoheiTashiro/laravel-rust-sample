import { Form } from '@inertiajs/react';

import AppLayout, { buttonClass, errorClass, inputClass } from '@/layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <h1 className="mb-6 text-2xl font-semibold">新しいメモ</h1>
            <Form action="/notes" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <label>
                            <span className="mb-1 block text-sm">タイトル</span>
                            <input type="text" name="title" required className={inputClass} />
                            {errors.title && <p className={errorClass}>{errors.title}</p>}
                        </label>
                        <label>
                            <span className="mb-1 block text-sm">本文</span>
                            <textarea name="body" rows={10} className={inputClass} />
                            {errors.body && <p className={errorClass}>{errors.body}</p>}
                        </label>
                        <div>
                            <button type="submit" disabled={processing} className={buttonClass}>
                                保存する
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
