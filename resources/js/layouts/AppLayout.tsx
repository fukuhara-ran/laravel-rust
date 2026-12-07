import { router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface User {
    id: number;
    name: string;
    email: string;
    role: string;
}

interface Auth {
    user: User | null;
    permissions: {
        manage_users: boolean;
        create_admin: boolean;
    };
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const {
        props: { auth, name, toast },
    } = usePage<{ auth: Auth; name: string; flash: { toast?: unknown } }>();

    const user = auth.user;
    const toastMessage = typeof toast === 'string' ? toast : null;

    return (
        <div className="min-h-screen bg-gray-50 text-gray-900">
            <header className="flex items-center justify-between border-b border-gray-200 bg-white px-6 py-4">
                <div className="flex items-center gap-6">
                    <span className="font-semibold">{name}</span>
                    <nav className="flex items-center gap-4 text-sm">
                        <a href="/dashboard">Dashboard</a>
                        {auth.permissions.manage_users && <a href="/users">Pengguna</a>}
                    </nav>
                </div>

                {user && (
                    <div className="flex items-center gap-4 text-sm">
                        <span>
                            {user.name} <span className="text-gray-500">({user.role})</span>
                        </span>
                        <button
                            type="button"
                            onClick={() => router.post('/logout')}
                            className="underline underline-offset-4"
                        >
                            Keluar
                        </button>
                    </div>
                )}
            </header>

            {toastMessage && (
                <div role="status" className="border-b border-green-200 bg-green-50 px-6 py-3 text-sm text-green-800">
                    {toastMessage}
                </div>
            )}

            <main className="mx-auto max-w-5xl px-6 py-8">{children}</main>
        </div>
    );
}
