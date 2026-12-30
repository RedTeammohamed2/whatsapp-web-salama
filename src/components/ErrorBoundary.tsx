import { Component, type ErrorInfo, type ReactNode } from 'react';

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
  errorMessage: string;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = {
    hasError: false,
    errorMessage: '',
  };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return {
      hasError: true,
      errorMessage: error.message || 'حدث خطأ غير متوقع في الواجهة',
    };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error('[SalamaWA ErrorBoundary]', error, info.componentStack);
  }

  render() {
    if (this.state.hasError) {
      return (
        <div
          dir="rtl"
          className="flex h-full w-full flex-col items-center justify-center gap-3 bg-[var(--bg-mica)] p-6 text-center text-[var(--text-primary)]"
        >
          <h2 className="m-0 text-base font-semibold">حدث خطأ غير متوقع في العرض</h2>
          <p className="m-0 max-w-md text-xs text-[var(--text-secondary)]">
            {this.state.errorMessage}
          </p>
          <button
            type="button"
            onClick={() => this.setState({ hasError: false, errorMessage: '' })}
            className="cursor-pointer rounded-lg bg-[var(--accent-primary)] px-4 py-2 text-xs font-semibold text-white hover:bg-[var(--accent-primary-hover)]"
          >
            إعادة تحميل الواجهة
          </button>
        </div>
      );
    }
    return this.props.children;
  }
}
