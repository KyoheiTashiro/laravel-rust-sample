import { Form, Link } from '@inertiajs/react';

import AppLayout, { buttonClass, inputClass } from '@/layouts/AppLayout';

type Props = {
    notes: {
        data: { id: number; title: string; updated_at: string }[];
        links: { url: string | null; label: string; active: boolean }[];
        last_page: number;
    };
    filters: { search: string | null };
};

export default function Index({ notes, filters }: Props) {
    return (
        <AppLayout>
            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">メモ</h1>
                <Link href="/notes/create" className={buttonClass}>
                    新しいメモ
                </Link>
            </div>
            <Form action="/notes" method="get" className="mb-6 flex gap-2">
                <input
                    type="search"
                    name="search"
                    defaultValue={filters.search ?? ''}
                    placeholder="タイトルと本文を検索"
                    aria-label="メモを検索"
                    className={inputClass}
                />
                <button type="submit" className={`${buttonClass} shrink-0`}>
                    検索
                </button>
            </Form>
            {notes.data.length === 0 ? (
                <p className="text-stone-600">
                    {filters.search ? '一致するメモはありません。' : 'メモはまだありません。'}
                </p>
            ) : (
                <ul className="divide-y divide-stone-200 rounded border border-stone-200 bg-white">
                    {notes.data.map((note) => (
                        <li key={note.id}>
                            <Link
                                href={`/notes/${note.id}`}
                                className="flex items-center justify-between px-4 py-3 hover:bg-stone-50"
                            >
                                <span>{note.title}</span>
                                <time className="text-sm text-stone-500">
                                    {new Date(note.updated_at).toLocaleString('ja-JP')}
                                </time>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
            {notes.last_page > 1 && (
                <nav aria-label="ページ" className="mt-6 flex flex-wrap gap-1 text-sm">
                    {notes.links.map((link, index) =>
                        link.url ? (
                            <Link
                                key={index}
                                href={link.url}
                                aria-current={link.active ? 'page' : undefined}
                                className={`rounded border px-3 py-1 ${
                                    link.active
                                        ? 'border-stone-900 bg-stone-900 text-white'
                                        : 'border-stone-300 bg-white hover:bg-stone-50'
                                }`}
                                dangerouslySetInnerHTML={{ __html: link.label }}
                            />
                        ) : (
                            <span
                                key={index}
                                className="px-3 py-1 text-stone-400"
                                dangerouslySetInnerHTML={{ __html: link.label }}
                            />
                        ),
                    )}
                </nav>
            )}
        </AppLayout>
    );
}
