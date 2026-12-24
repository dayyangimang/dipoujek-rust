function app() {
    return {
        shortcuts: [],
        tasks: [],
        notes: '',
        timer: {
            isRunning: false,
            remainingSeconds: 1500,
            sessionCount: 0,
            completedSessions: 0
        },
        timerInterval: null,
        currentTime: '',
        weekDays: [],
        calendarEvents: [],
        newTaskText: '',
        taskFilter: 'all',
        saveStatus: '',
        showAddShortcutModal: false,
        newShortcut: {
            label: '',
            url: '',
            icon: 'ti-external-link',
            category: 'other'
        },

        init() {
            this.loadShortcuts();
            this.loadTasks();
            this.loadNotes();
            this.loadTimer();
            this.loadCalendar();
            this.startClock();
            this.generateWeekDays();
            this.renderShortcuts();
            this.renderTasks();
        },

        async loadShortcuts() {
            try {
                const response = await fetch('/api/shortcuts');
                const data = await response.json();
                this.shortcuts = data.shortcuts || [];
                this.renderShortcuts();
            } catch (error) {
                console.error('Failed to load shortcuts:', error);
            }
        },

        renderShortcuts() {
            const grid = document.getElementById('shortcuts-grid');
            if (!grid) return;

            grid.innerHTML = this.shortcuts.map(s => `
                <div class="flex flex-col items-center gap-2 p-3 bg-gray-700 rounded hover:bg-gray-600 cursor-pointer transition-transform hover:scale-105" onclick="window.open('${s.url}', '_blank')">
                    <i class="${s.icon} text-2xl"></i>
                    <span class="text-xs text-center">${s.label}</span>
                </div>
            `).join('');
        },

        loadTasks() {
            const stored = localStorage.getItem('flowstate_tasks');
            this.tasks = stored ? JSON.parse(stored) : [];
            this.renderTasks();
        },

        saveTasks() {
            localStorage.setItem('flowstate_tasks', JSON.stringify(this.tasks));
        },

        addTask() {
            if (!this.newTaskText.trim()) return;

            this.tasks.push({
                id: 'task-' + Date.now(),
                text: this.newTaskText,
                completed: false,
                createdAt: new Date().toISOString()
            });

            this.newTaskText = '';
            this.saveTasks();
            this.renderTasks();
        },

        toggleTask(id) {
            const task = this.tasks.find(t => t.id === id);
            if (task) {
                task.completed = !task.completed;
                this.saveTasks();
                this.renderTasks();
            }
        },

        deleteTask(id) {
            this.tasks = this.tasks.filter(t => t.id !== id);
            this.saveTasks();
            this.renderTasks();
        },

        getFilteredTasks() {
            if (this.taskFilter === 'active') return this.tasks.filter(t => !t.completed);
            if (this.taskFilter === 'completed') return this.tasks.filter(t => t.completed);
            return this.tasks;
        },

        renderTasks() {
            const list = document.getElementById('tasks-list');
            if (!list) return;

            const filtered = this.getFilteredTasks();
            if (filtered.length === 0) {
                list.innerHTML = '<div class="text-xs text-gray-500">No tasks. Add one to get started!</div>';
                return;
            }

            list.innerHTML = filtered.map(task => `
                <div class="flex items-center gap-2 group">
                    <input type="checkbox" ${task.completed ? 'checked' : ''}
                           onchange="window.appInstance.toggleTask('${task.id}')"
                           class="w-4 h-4 rounded bg-gray-700 border-gray-600">
                    <span class="flex-1 text-sm ${task.completed ? 'line-through opacity-50' : ''}">${task.text}</span>
                    <button onclick="window.appInstance.deleteTask('${task.id}')"
                            class="opacity-0 group-hover:opacity-100 text-gray-500 hover:text-red-400">
                        <i class="ti ti-trash text-sm"></i>
                    </button>
                </div>
            `).join('');
        },

        loadNotes() {
            const stored = localStorage.getItem('flowstate_notes');
            this.notes = stored || '';
        },

        autoSaveNotes() {
            clearTimeout(this.notesTimeout);
            this.saveStatus = 'saving';
            this.notesTimeout = setTimeout(() => {
                localStorage.setItem('flowstate_notes', this.notes);
                this.saveStatus = 'saved';
                setTimeout(() => this.saveStatus = '', 3000);
            }, 500);
        },

        clearNotes() {
            if (confirm('Clear all notes?')) {
                this.notes = '';
                localStorage.removeItem('flowstate_notes');
            }
        },

        loadTimer() {
            const stored = localStorage.getItem('flowstate_timer');
            if (stored) {
                const data = JSON.parse(stored);
                this.timer = { ...this.timer, ...data };
            }
        },

        saveTimer() {
            localStorage.setItem('flowstate_timer', JSON.stringify(this.timer));
        },

        get timerDisplay() {
            const mins = Math.floor(this.timer.remainingSeconds / 60);
            const secs = this.timer.remainingSeconds % 60;
            return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
        },

        startTimer() {
            if (this.timer.isRunning) return;

            this.timer.isRunning = true;
            this.timerInterval = setInterval(() => {
                if (this.timer.remainingSeconds > 0) {
                    this.timer.remainingSeconds--;
                    this.saveTimer();
                } else {
                    this.completeSession();
                }
            }, 1000);
        },

        pauseTimer() {
            this.timer.isRunning = false;
            clearInterval(this.timerInterval);
            this.saveTimer();
        },

        resetTimer() {
            this.pauseTimer();
            this.timer.remainingSeconds = 1500;
            this.saveTimer();
        },

        completeSession() {
            this.pauseTimer();
            this.timer.sessionCount++;
            this.timer.completedSessions++;
            this.timer.remainingSeconds = 1500;
            this.saveTimer();

            if ('Notification' in window && Notification.permission === 'granted') {
                new Notification('Pomodoro Complete!', { body: 'Take a break!' });
            }
        },

        startClock() {
            this.updateClock();
            setInterval(() => this.updateClock(), 1000);
        },

        updateClock() {
            const now = new Date();
            const days = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
            const months = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

            const time = now.toLocaleTimeString('en-US', { hour12: false });
            const date = `${days[now.getDay()]}, ${months[now.getMonth()]} ${now.getDate()}, ${now.getFullYear()}`;

            this.currentTime = `${date} • ${time}`;
        },

        generateWeekDays() {
            const today = new Date();
            const days = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
            const currentDay = today.getDay();
            const monday = new Date(today);
            monday.setDate(today.getDate() - currentDay + (currentDay === 0 ? -6 : 1));

            this.weekDays = Array.from({ length: 7 }, (_, i) => {
                const day = new Date(monday);
                day.setDate(monday.getDate() + i);
                return {
                    name: days[day.getDay()],
                    date: day.toISOString().split('T')[0]
                };
            });
        },

        isToday(date) {
            return date === new Date().toISOString().split('T')[0];
        },

        loadCalendar() {
            const stored = localStorage.getItem('flowstate_calendar_events');
            this.calendarEvents = stored ? JSON.parse(stored) : [];
        },

        selectCalendarDay(date) {
            const events = this.calendarEvents.filter(e => e.date === date);
            alert(`Events on ${date}:\n${events.length > 0 ? events.map(e => `${e.time} - ${e.title}`).join('\n') : 'No events'}`);
        }
    };
}

// Make app instance globally accessible for event handlers
document.addEventListener('alpine:init', () => {
    Alpine.data('app', app);
});

document.addEventListener('DOMContentLoaded', () => {
    setTimeout(() => {
        const appElement = document.querySelector('[x-data="app()"]');
        if (appElement) {
            window.appInstance = appElement.__x.$data;
        }
    }, 100);
});
