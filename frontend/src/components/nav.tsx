import Link from "next/link";

export default function NavBar() {
    return (
        <nav className="flex flex-row gap-3 items-center justify-end px-8 py-4 bg-black text-white">
            <Link href="/input" className="text-sm text-gray-400"> Input </Link>
            <Link href="/chatbot" className="text-sm text-gray-400"> ChatBot </Link>
            <Link href="/profile" className="text-sm text-gray-400"> Profile </Link>
        </nav>
    );
}