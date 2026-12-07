import { Link, router, usePage } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface User {
    id: number;
    name: string;
    email: string;
    role: string;
}

interface Paginator {
    data: User[];
    links: { label: string; url: string | null; active: boolean }[];
}

interface Props {
    users: Paginator;
}

export default function Index({ users }: Props) {
    const {
        props: {
            auth: { user, permissions },
        },
    } = usePage<{ auth: { user: User; permissions: { manage_users: boolean; create_admin: boolean } } }>();

    return (
        <AppLayout>
            <div className="mb-4 flex items-center justify-between">
                <h1 className="text-xl font-semibold">Pengguna</h1>
                {permissions.manage_users && (
                    <Link href="/users/create" className="rounded bg-gray-900 px-4 py-2 text-sm text-white">
                        Tambah pengguna
                    </Link>
                )}
            </div>

            <table className="w-full text-sm">
                <thead>
                    <tr className="border-b border-gray-200 text-left text-gray-500">
                        <th className="py-2">Nama</th>
                        <th className="py-2">Email</th>
                        <th className="py-2">Role</th>
                        <th className="py-2" />
                    </tr>
                </thead>
                <tbody>
                    {users.data.map((target) => (
                        <tr key={target.id} className="border-b border-gray-100">
                            <td className="py-2">{target.name}</td>
                            <td className="py-2">{target.email}</td>
                            <td className="py-2">{target.role}</td>
                            <td className="py-2 text-right">
                                <span className="space-x-4">
                                    <Link href={`/users/${target.id}/edit`} className="underline underline-offset-4">
                                        Ubah
                                    </Link>
                                    {permissions.manage_users &&
                                        target.id !== user.id &&
                                        target.role !== 'superadmin' && (
                                            <button
                                                type="button"
                                                onClick={() => router.delete(`/users/${target.id}`)}
                                                className="text-red-600 underline underline-offset-4"
                                            >
                                                Hapus
                                            </button>
                                        )}
                                </span>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>

            <nav className="mt-4 flex justify-center gap-1 text-sm">
                {users.links.map((link, index) =>
                    link.url ? (
                        <Link
                            key={index}
                            href={link.url}
                            className={link.active ? 'rounded bg-gray-900 px-3 py-1 text-white' : 'rounded px-3 py-1'}
                            dangerouslySetInnerHTML={{ __html: link.label }}
                        />
                    ) : (
                        <span
                            key={index}
                            className="rounded px-3 py-1 text-gray-400"
                            dangerouslySetInnerHTML={{ __html: link.label }}
                        />
                    ),
                )}
            </nav>
        </AppLayout>
    );
}
