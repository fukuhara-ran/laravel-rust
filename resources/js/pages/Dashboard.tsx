import { usePage } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';

interface User {
    id: number;
    name: string;
    email: string;
    role: string;
}

interface Props {
    user: User;
}

export default function Dashboard({ user }: Props) {
    const {
        props: { auth },
    } = usePage<{ auth: { permissions: { manage_users: boolean; create_admin: boolean } } }>();

    return (
        <AppLayout>
            <h1 className="mb-4 text-xl font-semibold">Dashboard</h1>

            <dl className="grid max-w-md gap-2 text-sm">
                <div className="flex justify-between border-b border-gray-200 pb-2">
                    <dt className="text-gray-500">Nama</dt>
                    <dd>{user.name}</dd>
                </div>
                <div className="flex justify-between border-b border-gray-200 pb-2">
                    <dt className="text-gray-500">Email</dt>
                    <dd>{user.email}</dd>
                </div>
                <div className="flex justify-between border-b border-gray-200 pb-2">
                    <dt className="text-gray-500">Role</dt>
                    <dd>{user.role}</dd>
                </div>
                {auth.permissions.manage_users && (
                    <div className="flex justify-between border-b border-gray-200 pb-2">
                        <dt className="text-gray-500">Kelola pengguna</dt>
                        <dd>{auth.permissions.create_admin ? 'Termasuk admin' : 'Pengguna biasa'}</dd>
                    </div>
                )}
            </dl>
        </AppLayout>
    );
}
