// UI Components and Helpers

// Toast Notifications
const Toast = {
    show(message, type = 'info', duration = 3000) {
        const container = document.getElementById('toast-container');
        
        const toast = document.createElement('div');
        toast.className = `toast toast-${type}`;
        
        toast.innerHTML = `
            <div class="toast-title">${this.getTitleForType(type)}</div>
            <div class="toast-message">${message}</div>
        `;
        
        container.appendChild(toast);
        
        setTimeout(() => {
            toast.style.opacity = '0';
            setTimeout(() => {
                container.removeChild(toast);
            }, 300);
        }, duration);
    },
    
    getTitleForType(type) {
        const titles = {
            success: '✓ Success',
            error: '✗ Error',
            info: 'ℹ Info',
            warning: '⚠ Warning'
        };
        return titles[type] || 'Info';
    },
    
    success(message) {
        this.show(message, 'success');
    },
    
    error(message) {
        this.show(message, 'error');
    },
    
    info(message) {
        this.show(message, 'info');
    }
};

// Modal Manager
const Modal = {
    open(modalId) {
        const modal = document.getElementById(modalId);
        if (modal) {
            modal.classList.add('active');
        }
    },
    
    close(modalId) {
        const modal = document.getElementById(modalId);
        if (modal) {
            modal.classList.remove('active');
        }
    },
    
    setupCloseHandlers() {
        // Close on background click
        document.querySelectorAll('.modal').forEach(modal => {
            modal.addEventListener('click', (e) => {
                if (e.target === modal) {
                    modal.classList.remove('active');
                }
            });
        });
        
        // Close on X button click
        document.querySelectorAll('.modal-close').forEach(btn => {
            btn.addEventListener('click', () => {
                const modal = btn.closest('.modal');
                if (modal) {
                    modal.classList.remove('active');
                }
            });
        });
    }
};

// Table Renderer
const Table = {
    renderSources(sources) {
        const tbody = document.getElementById('sources-tbody');
        
        if (!sources || sources.length === 0) {
            tbody.innerHTML = '<tr><td colspan="4" class="empty-state">No input sources configured</td></tr>';
            return;
        }
        
        tbody.innerHTML = sources.map(source => {
            const location = source.device || source.endpoint || 'N/A';
            const statusBadge = `<span class="badge badge-success">${source.status}</span>`;
            
            return `
                <tr>
                    <td><strong>${source.id}</strong></td>
                    <td>${source.source_type}</td>
                    <td><code>${location}</code></td>
                    <td>${statusBadge}</td>
                </tr>
            `;
        }).join('');
    },
    
    renderCameras(cameras) {
        const tbody = document.getElementById('cameras-tbody');
        
        if (!cameras || cameras.length === 0) {
            tbody.innerHTML = '<tr><td colspan="6" class="empty-state">No virtual cameras created</td></tr>';
            return;
        }
        
        tbody.innerHTML = cameras.map(camera => {
            const app = camera.connected_app 
                ? `${camera.connected_app.name} (PID: ${camera.connected_app.pid})`
                : '<span class="badge badge-warning">None</span>';
            
            const fps = camera.stats.fps > 0 ? camera.stats.fps.toFixed(1) : '--';
            const frames = camera.stats.frames_written.toLocaleString();
            
            return `
                <tr>
                    <td><strong>${camera.id}</strong></td>
                    <td><code>${camera.device}</code></td>
                    <td>${app}</td>
                    <td>${fps}</td>
                    <td>${frames}</td>
                    <td>
                        <button class="btn btn-danger btn-sm" onclick="deleteCamera('${camera.id}')">
                            Delete
                        </button>
                    </td>
                </tr>
            `;
        }).join('');
    },
    
    renderNodes(nodes) {
        const tbody = document.getElementById('nodes-tbody');
        
        if (!nodes || nodes.length === 0) {
            tbody.innerHTML = '<tr><td colspan="7" class="empty-state">No processing nodes registered</td></tr>';
            return;
        }
        
        tbody.innerHTML = nodes.map(node => {
            const statusBadge = node.status === 'active' 
                ? '<span class="badge badge-success">Active</span>'
                : '<span class="badge badge-danger">Inactive</span>';
            
            return `
                <tr>
                    <td><strong>${node.node_id}</strong></td>
                    <td>${node.node_type}</td>
                    <td>${node.pid}</td>
                    <td><span class="badge badge-info">${node.mode}</span></td>
                    <td><code>${node.input_from || 'N/A'}</code></td>
                    <td><code>${node.output_to}</code></td>
                    <td>${statusBadge}</td>
                </tr>
            `;
        }).join('');
    },
    
    renderRoutes(routes) {
        const container = document.getElementById('routes-list');
        
        if (!routes || routes.length === 0) {
            container.innerHTML = '<div class="empty-state">No routes configured</div>';
            return;
        }
        
        container.innerHTML = routes.map(route => `
            <div class="route-item">
                <div class="route-info">
                    <div class="route-path">
                        <code>${route.input}</code>
                        <span class="route-arrow">→</span>
                        <code>${route.outputs.join(', ')}</code>
                    </div>
                    <div class="route-details">
                        Transform: ${route.transform || 'none'}
                    </div>
                </div>
                <button class="btn btn-danger btn-sm" onclick="deleteRoute('${route.id}')">
                    Delete
                </button>
            </div>
        `).join('');
    }
};

// Stats Updater
const Stats = {
    update(stats) {
        if (stats.system) {
            this.updateElement('stat-uptime', this.formatUptime(stats.system.uptime_seconds));
            this.updateElement('stat-frames', stats.system.total_frames_processed.toLocaleString());
            this.updateElement('stat-sources', stats.system.sources_active);
            this.updateElement('stat-cameras', stats.system.cameras_active);
            this.updateElement('stat-routes', stats.system.routes_active);
            this.updateElement('stat-nodes', stats.system.nodes_registered);
        }
    },
    
    updateElement(id, value) {
        const element = document.getElementById(id);
        if (element) {
            element.textContent = value;
        }
    },
    
    formatUptime(seconds) {
        const days = Math.floor(seconds / 86400);
        const hours = Math.floor((seconds % 86400) / 3600);
        const minutes = Math.floor((seconds % 3600) / 60);
        
        if (days > 0) {
            return `${days}d ${hours}h ${minutes}m`;
        } else if (hours > 0) {
            return `${hours}h ${minutes}m`;
        } else {
            return `${minutes}m`;
        }
    }
};

// Utility Functions
function formatBytes(bytes) {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return Math.round(bytes / Math.pow(k, i) * 100) / 100 + ' ' + sizes[i];
}

function escapeHtml(text) {
    const map = {
        '&': '&amp;',
        '<': '&lt;',
        '>': '&gt;',
        '"': '&quot;',
        "'": '&#039;'
    };
    return text.replace(/[&<>"']/g, m => map[m]);
}
