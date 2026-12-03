import { Form, Link } from '@inertiajs/react';

import AppLayout, { buttonClass, errorClass, inputClass } from '@/layouts/AppLayout';

type Props = {
    note: { id: number; title: string; body: string | null };
};

export default function Edit({ note }: Props) {
    return (
        <AppLayout>
            <h1 className="mb-6 text-2xl font-semibold">メモを編集</h1>
            <Form action={`/notes/${note.id}`} method="put" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <label>
                            <span className="mb-1 block text-sm">タイトル</span>
                            <input type="text" name="title" defaultValue={note.title} required className={inputClass} />
                            {errors.title && <p className={errorClass}>{errors.title}</p>}
                        </label>
                        <label>
                            <span className="mb-1 block text-sm">本文</span>
                            <textarea name="body" rows={10} defaultValue={note.body ?? ''} className={inputClass} />
                            {errors.body && <p className={errorClass}>{errors.body}</p>}
                        </label>
                        <div className="flex items-center gap-4">
                            <button type="submit" disabled={processing} className={buttonClass}>
                                更新する
                            </button>
                            <Link href={`/notes/${note.id}`} className="text-sm underline">
                                キャンセル
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
