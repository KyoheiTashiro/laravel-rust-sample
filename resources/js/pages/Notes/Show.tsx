import { Form, Link } from '@inertiajs/react';

import AppLayout, { buttonClass, errorClass } from '@/layouts/AppLayout';

type Props = {
    note: { id: number; title: string; body: string | null };
    attachments: { id: number; name: string; size: number }[];
};

export default function Show({ note, attachments }: Props) {
    return (
        <AppLayout>
            <div className="mb-6 flex items-start justify-between gap-4">
                <h1 className="text-2xl font-semibold">{note.title}</h1>
                <div className="flex shrink-0 items-center gap-4 text-sm">
                    <Link href={`/notes/${note.id}/edit`} className="underline">
                        編集
                    </Link>
                    <Form action={`/notes/${note.id}`} method="delete">
                        <button type="submit" className="text-red-600 underline">
                            削除
                        </button>
                    </Form>
                </div>
            </div>

            <p className="mb-8 whitespace-pre-wrap">{note.body}</p>

            <h2 className="mb-3 text-lg font-semibold">添付ファイル</h2>
            {attachments.length > 0 && (
                <ul className="mb-4 divide-y divide-stone-200 rounded border border-stone-200 bg-white">
                    {attachments.map((attachment) => (
                        <li key={attachment.id} className="flex items-center justify-between gap-4 px-4 py-3">
                            <a href={`/notes/${note.id}/attachments/${attachment.id}`} className="truncate underline">
                                {attachment.name}
                            </a>
                            <div className="flex shrink-0 items-center gap-4 text-sm">
                                <span className="text-stone-500">{Math.ceil(attachment.size / 1024)} KB</span>
                                <Form action={`/notes/${note.id}/attachments/${attachment.id}`} method="delete">
                                    <button type="submit" className="text-red-600 underline">
                                        削除
                                    </button>
                                </Form>
                            </div>
                        </li>
                    ))}
                </ul>
            )}

            <Form
                action={`/notes/${note.id}/attachments`}
                method="post"
                resetOnSuccess
                className="flex items-center gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <div>
                            <input
                                type="file"
                                name="file"
                                required
                                className="text-sm file:mr-3 file:cursor-pointer file:rounded file:border file:border-stone-300 file:bg-white file:px-3 file:py-1.5 file:text-sm hover:file:bg-stone-100"
                            />
                            {errors.file && <p className={errorClass}>{errors.file}</p>}
                        </div>
                        <button type="submit" disabled={processing} className={buttonClass}>
                            アップロード
                        </button>
                    </>
                )}
            </Form>
            <p className="mt-2 text-sm text-stone-500">1 ファイル 10MB まで。</p>
        </AppLayout>
    );
}
